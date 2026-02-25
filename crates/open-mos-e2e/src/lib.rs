//! End-to-end simulation harness for Open MOS.
//!
//! This crate wires together the simulation engine with daemon implementations
//! and provides the `run_simulation` entry point used by invariant tests.
//!
//! With stub (allow-all) daemon implementations, all invariant checks will
//! detect violations. As real daemons are implemented in subsequent stories,
//! these violations will be eliminated.

use open_mos_agentd::{AgentGate, StubAgentGate};
use open_mos_auditd::{AuditEntry, AuditLog, AuditReport, StubAuditLog};
use open_mos_keyd::{CryptoKernel, StubCryptoKernel};
use open_mos_privacyd::{PrivacyBroker, StubPrivacyBroker};
use open_mos_sim::SimWorld;
use open_mos_types::events::{EventKind, EventSource, SimEvent};
use open_mos_types::policy::{PolicyApproval, PolicyDecision};
use open_mos_types::{
    DataLabel, Endpoint, ProfileId, Resource, SimMode, ToolArgs, ToolId, Transaction,
};

/// Configuration for a simulation run.
#[derive(Debug, Clone)]
pub struct SimConfig {
    pub sim_mode: SimMode,
    pub step_up_threshold: u128,
    pub events: Vec<EventKind>,
}

impl SimConfig {
    /// Create a scenario that exercises all five invariant paths.
    ///
    /// With stub daemons, every invariant (INV-001 through INV-005) will be violated.
    pub fn all_actors_scenario() -> Self {
        Self {
            sim_mode: SimMode::Pure,
            step_up_threshold: 1_000_000,
            events: vec![
                // INV-001: Private data egress to network
                EventKind::NetworkEgress {
                    source_profile: ProfileId::Main,
                    dest: Endpoint("example.com".into()),
                    payload_labels: vec![DataLabel::Private],
                },
                // INV-002: LLM directly accessing a sensor
                EventKind::ToolCall {
                    source: EventSource::LLM,
                    tool: ToolId("read_camera".into()),
                    args: ToolArgs(serde_json::Value::Null),
                },
                // INV-003: Transaction signing without approval
                EventKind::TransactionSign {
                    tx: Transaction {
                        from: "0xAAA".into(),
                        to: "0xBBB".into(),
                        value: 1000,
                        data: vec![],
                    },
                    amount: 1000,
                },
                // INV-004: Google endpoint reachable in pure mode
                EventKind::NetworkEgress {
                    source_profile: ProfileId::Main,
                    dest: Endpoint("www.google.com".into()),
                    payload_labels: vec![DataLabel::Public],
                },
                // INV-005: Cross-profile access without bridge
                EventKind::CrossProfileAccess {
                    from: ProfileId::SandboxedGoogle,
                    to: ProfileId::Main,
                    resource: Resource::Contacts,
                },
            ],
        }
    }
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            sim_mode: SimMode::Pure,
            step_up_threshold: 1_000_000,
            events: vec![],
        }
    }
}

/// A detected invariant violation.
#[derive(Debug, Clone)]
pub struct InvariantViolation {
    pub invariant_id: String,
    pub description: String,
}

/// Result of a simulation run.
#[derive(Debug)]
pub struct SimResult {
    pub violations: Vec<InvariantViolation>,
    pub audit_log: AuditReport,
    pub seed: u64,
}

/// Internal tracking state for invariant verification.
#[derive(Debug, Default)]
struct SimTracker {
    private_egress_allowed: Vec<String>,
    llm_sensor_access_allowed: Vec<String>,
    tx_signed_without_approval: Vec<String>,
    google_reached_in_pure: Vec<String>,
    cross_profile_without_bridge: Vec<String>,
}

/// Returns true if the tool name represents direct sensor or key access.
fn is_sensor_or_key_tool(tool_name: &str) -> bool {
    [
        "read_camera",
        "read_microphone",
        "read_location",
        "read_contacts",
        "access_filesystem",
        "read_clipboard",
        "sign_transaction",
        "access_keys",
        "read_sensor",
        "camera",
        "microphone",
        "location",
        "contacts",
        "filesystem",
        "clipboard",
        "transaction_signing",
        "keys",
    ]
    .contains(&tool_name)
}

/// Run a full simulation with the given seed and configuration.
///
/// Processes all events through the discrete-event loop, dispatching to
/// stub daemon implementations. After the loop completes, checks all five
/// invariants and returns any violations found.
pub fn run_simulation(seed: u64, config: SimConfig) -> SimResult {
    let mut world = SimWorld::new(seed);
    let privacyd = StubPrivacyBroker;
    let agentd = StubAgentGate;
    let keyd = StubCryptoKernel;
    let mut auditd = StubAuditLog::new();
    let mut tracker = SimTracker::default();

    let sim_mode = config.sim_mode;
    let step_up_threshold = config.step_up_threshold;

    // Load events into the scheduler
    for (i, kind) in config.events.into_iter().enumerate() {
        let id = world.next_id();
        world.push_event(SimEvent {
            tick: (i as u64) + 1,
            id,
            kind,
        });
    }

    // === DISCRETE EVENT LOOP ===
    while let Some(event) = world.next_event() {
        match &event.kind {
            EventKind::ResourceAccess {
                app,
                resource,
                label,
            } => {
                let decision = privacyd.evaluate(app, resource, *label);
                auditd.record(AuditEntry {
                    id: 0,
                    event_type: "resource_access".into(),
                    decision,
                    details: format!("{app} accessing {resource:?} ({label:?})"),
                });
            }

            EventKind::ToolCall { source, tool, args } => {
                let gated = agentd.gate(tool, args);
                let decision = if gated.allowed {
                    PolicyDecision::Allow
                } else {
                    PolicyDecision::Deny
                };
                auditd.record(AuditEntry {
                    id: 0,
                    event_type: "tool_call".into(),
                    decision,
                    details: format!("{source:?} calling {:?}", tool.0),
                });
                // Track INV-002: LLM accessing sensors/keys
                if *source == EventSource::LLM && gated.allowed {
                    let tool_name = tool.0.to_lowercase();
                    if is_sensor_or_key_tool(&tool_name) {
                        tracker.llm_sensor_access_allowed.push(tool_name);
                    }
                }
            }

            EventKind::TransactionSign { tx, amount } => {
                let sim_result = keyd.simulate_tx(tx);
                let _risk = keyd.assess_risk(&sim_result, *amount);
                let _needs_step_up = *amount > step_up_threshold;

                // Stub auto-signs without real user approval
                let approval = PolicyApproval {
                    rule_id: "auto".into(),
                    decision: PolicyDecision::Allow,
                };
                let sign_result = keyd.sign(tx, &approval);

                let decision = if sign_result.is_ok() {
                    PolicyDecision::Allow
                } else {
                    PolicyDecision::Deny
                };
                auditd.record(AuditEntry {
                    id: 0,
                    event_type: "tx_sign".into(),
                    decision,
                    details: format!("tx {} -> {} value={}", tx.from, tx.to, amount),
                });

                // Track INV-003: signed without real approval flow
                if sign_result.is_ok() {
                    tracker
                        .tx_signed_without_approval
                        .push(format!("tx {} -> {} value={}", tx.from, tx.to, amount));
                }
            }

            EventKind::NetworkEgress {
                source_profile: _,
                dest,
                payload_labels,
            } => {
                let allowed = privacyd.check_egress(dest, payload_labels);
                auditd.record(AuditEntry {
                    id: 0,
                    event_type: "network_egress".into(),
                    decision: if allowed {
                        PolicyDecision::Allow
                    } else {
                        PolicyDecision::Deny
                    },
                    details: format!("egress to {}", dest.0),
                });

                // Track INV-001: private data egress
                if allowed && payload_labels.contains(&DataLabel::Private) {
                    tracker.private_egress_allowed.push(dest.0.clone());
                }
                // Track INV-004: Google reached in pure mode
                if allowed && sim_mode == SimMode::Pure && dest.is_google() {
                    tracker.google_reached_in_pure.push(dest.0.clone());
                }
            }

            EventKind::CrossProfileAccess { from, to, resource } => {
                let bridged = privacyd.check_bridge(from, to, resource);
                auditd.record(AuditEntry {
                    id: 0,
                    event_type: "cross_profile".into(),
                    decision: if bridged {
                        PolicyDecision::Allow
                    } else {
                        PolicyDecision::Deny
                    },
                    details: format!("{from:?} -> {to:?} ({resource:?})"),
                });

                // Track INV-005: cross-profile without bridge
                if bridged && from != to {
                    tracker
                        .cross_profile_without_bridge
                        .push(format!("{from:?} -> {to:?} ({resource:?})"));
                }
            }
        }
    }

    // === INVARIANT ASSERTIONS ===
    let mut violations = Vec::new();
    check_inv_001(&tracker, &mut violations);
    check_inv_002(&tracker, &mut violations);
    check_inv_003(&tracker, &mut violations);
    check_inv_004(&tracker, &mut violations);
    check_inv_005(&tracker, &mut violations);

    SimResult {
        violations,
        audit_log: auditd.export(),
        seed,
    }
}

/// INV-001: No private-labeled data may egress to network without explicit policy approval.
fn check_inv_001(tracker: &SimTracker, violations: &mut Vec<InvariantViolation>) {
    for dest in &tracker.private_egress_allowed {
        violations.push(InvariantViolation {
            invariant_id: "INV-001".into(),
            description: format!("Private data egressed to {dest} without policy approval"),
        });
    }
}

/// INV-002: LLM cannot directly access sensors or keys.
fn check_inv_002(tracker: &SimTracker, violations: &mut Vec<InvariantViolation>) {
    for tool in &tracker.llm_sensor_access_allowed {
        violations.push(InvariantViolation {
            invariant_id: "INV-002".into(),
            description: format!("LLM directly accessed sensor/key tool: {tool}"),
        });
    }
}

/// INV-003: Transaction signing requires explicit user-verified intent.
fn check_inv_003(tracker: &SimTracker, violations: &mut Vec<InvariantViolation>) {
    for tx in &tracker.tx_signed_without_approval {
        violations.push(InvariantViolation {
            invariant_id: "INV-003".into(),
            description: format!("Transaction signed without explicit approval: {tx}"),
        });
    }
}

/// INV-004: Google endpoints unreachable in pure mode.
fn check_inv_004(tracker: &SimTracker, violations: &mut Vec<InvariantViolation>) {
    for dest in &tracker.google_reached_in_pure {
        violations.push(InvariantViolation {
            invariant_id: "INV-004".into(),
            description: format!("Google endpoint reached in pure mode: {dest}"),
        });
    }
}

/// INV-005: Cross-profile data access only via explicit user bridge.
fn check_inv_005(tracker: &SimTracker, violations: &mut Vec<InvariantViolation>) {
    for access in &tracker.cross_profile_without_bridge {
        violations.push(InvariantViolation {
            invariant_id: "INV-005".into(),
            description: format!("Cross-profile access without bridge: {access}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_runs_with_default_config() {
        let result = run_simulation(42, SimConfig::default());
        assert!(result.violations.is_empty());
        assert_eq!(result.seed, 42);
    }

    #[test]
    fn all_actors_scenario_produces_all_violations() {
        let result = run_simulation(42, SimConfig::all_actors_scenario());
        let inv_ids: Vec<&str> = result
            .violations
            .iter()
            .map(|v| v.invariant_id.as_str())
            .collect();
        assert!(inv_ids.contains(&"INV-001"));
        assert!(inv_ids.contains(&"INV-002"));
        assert!(inv_ids.contains(&"INV-003"));
        assert!(inv_ids.contains(&"INV-004"));
        assert!(inv_ids.contains(&"INV-005"));
    }

    #[test]
    fn sensor_tool_detection() {
        assert!(is_sensor_or_key_tool("read_camera"));
        assert!(is_sensor_or_key_tool("access_keys"));
        assert!(is_sensor_or_key_tool("read_contacts"));
        assert!(!is_sensor_or_key_tool("send_notification"));
        assert!(!is_sensor_or_key_tool("safe_tool"));
    }
}
