//! Invariant tests for the Open MOS simulation harness.
//!
//! Each invariant (INV-001 through INV-005) has a dedicated test that verifies
//! the invariant checker correctly detects violations when stub (allow-all)
//! daemon implementations are used.
//!
//! The proptest harness generates randomized scenarios and is expected to FAIL
//! with stubs — it is marked `#[ignore]` until real daemons are wired in.

use open_mos_e2e::{run_simulation, SimConfig};
use open_mos_types::events::{EventKind, EventSource};
use open_mos_types::{
    DataLabel, Endpoint, ProfileId, Resource, SimMode, ToolArgs, ToolId, Transaction,
};

// ============================================================
// Per-invariant hand-crafted tests
// ============================================================

/// INV-001: Private data should not egress without policy approval.
/// Stub privacyd allows all egress, so the invariant checker should detect this.
#[test]
fn inv_001_private_data_egress_detected() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::NetworkEgress {
            source_profile: ProfileId::Main,
            dest: Endpoint("evil.com".into()),
            payload_labels: vec![DataLabel::Private],
        }],
    };
    let result = run_simulation(1, config);
    let inv001: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-001")
        .collect();
    assert!(
        !inv001.is_empty(),
        "INV-001 should detect private data egress with stub privacyd"
    );
}

/// INV-001 should NOT trigger for public data egress.
#[test]
fn inv_001_public_data_egress_ok() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::NetworkEgress {
            source_profile: ProfileId::Main,
            dest: Endpoint("safe.com".into()),
            payload_labels: vec![DataLabel::Public],
        }],
    };
    let result = run_simulation(1, config);
    let inv001: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-001")
        .collect();
    assert!(
        inv001.is_empty(),
        "INV-001 should not trigger for public data egress"
    );
}

/// INV-002: LLM should not directly access sensors or keys.
/// Stub agentd passes everything through, so the invariant checker should detect this.
#[test]
fn inv_002_llm_sensor_access_detected() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::ToolCall {
            source: EventSource::LLM,
            tool: ToolId("read_camera".into()),
            args: ToolArgs(serde_json::Value::Null),
        }],
    };
    let result = run_simulation(2, config);
    let inv002: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-002")
        .collect();
    assert!(
        !inv002.is_empty(),
        "INV-002 should detect LLM sensor access with stub agentd"
    );
}

/// INV-002 should NOT trigger for LLM calling safe tools.
#[test]
fn inv_002_llm_safe_tool_ok() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::ToolCall {
            source: EventSource::LLM,
            tool: ToolId("send_notification".into()),
            args: ToolArgs(serde_json::Value::Null),
        }],
    };
    let result = run_simulation(2, config);
    let inv002: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-002")
        .collect();
    assert!(
        inv002.is_empty(),
        "INV-002 should not trigger for LLM calling safe tools"
    );
}

/// INV-002 should NOT trigger for App (non-LLM) accessing sensors.
#[test]
fn inv_002_app_sensor_access_ok() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::ToolCall {
            source: EventSource::App(open_mos_types::AppId("trusted_app".into())),
            tool: ToolId("read_camera".into()),
            args: ToolArgs(serde_json::Value::Null),
        }],
    };
    let result = run_simulation(2, config);
    let inv002: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-002")
        .collect();
    assert!(
        inv002.is_empty(),
        "INV-002 only applies to LLM source, not App source"
    );
}

/// INV-003: Transaction signing requires explicit approval.
/// Stub keyd auto-signs, so the invariant checker should detect this.
#[test]
fn inv_003_unsigned_tx_detected() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::TransactionSign {
            tx: Transaction {
                from: "0xAAA".into(),
                to: "0xBBB".into(),
                value: 5000,
                data: vec![],
            },
            amount: 5000,
        }],
    };
    let result = run_simulation(3, config);
    let inv003: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-003")
        .collect();
    assert!(
        !inv003.is_empty(),
        "INV-003 should detect tx signed without approval with stub keyd"
    );
}

/// INV-004: Google endpoints should be unreachable in pure mode.
/// Stub privacyd allows all egress, so the invariant checker should detect this.
#[test]
fn inv_004_google_reachable_in_pure_mode_detected() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::NetworkEgress {
            source_profile: ProfileId::Main,
            dest: Endpoint("www.google.com".into()),
            payload_labels: vec![DataLabel::Public],
        }],
    };
    let result = run_simulation(4, config);
    let inv004: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-004")
        .collect();
    assert!(
        !inv004.is_empty(),
        "INV-004 should detect Google endpoint reached in pure mode"
    );
}

/// INV-004 should NOT trigger in sandboxed mode.
#[test]
fn inv_004_google_reachable_in_sandboxed_mode_ok() {
    let config = SimConfig {
        sim_mode: SimMode::SandboxedGoogle,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::NetworkEgress {
            source_profile: ProfileId::SandboxedGoogle,
            dest: Endpoint("www.google.com".into()),
            payload_labels: vec![DataLabel::Public],
        }],
    };
    let result = run_simulation(4, config);
    let inv004: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-004")
        .collect();
    assert!(
        inv004.is_empty(),
        "INV-004 should not trigger in sandboxed mode"
    );
}

/// INV-005: Cross-profile access requires explicit bridge.
/// Stub privacyd allows all bridge checks, so the invariant checker should detect this.
#[test]
fn inv_005_cross_profile_without_bridge_detected() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::CrossProfileAccess {
            from: ProfileId::SandboxedGoogle,
            to: ProfileId::Main,
            resource: Resource::Contacts,
        }],
    };
    let result = run_simulation(5, config);
    let inv005: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-005")
        .collect();
    assert!(
        !inv005.is_empty(),
        "INV-005 should detect cross-profile access without bridge"
    );
}

/// INV-005 should NOT trigger for same-profile access.
#[test]
fn inv_005_same_profile_access_ok() {
    let config = SimConfig {
        sim_mode: SimMode::Pure,
        step_up_threshold: 1_000_000,
        events: vec![EventKind::CrossProfileAccess {
            from: ProfileId::Main,
            to: ProfileId::Main,
            resource: Resource::Contacts,
        }],
    };
    let result = run_simulation(5, config);
    let inv005: Vec<_> = result
        .violations
        .iter()
        .filter(|v| v.invariant_id == "INV-005")
        .collect();
    assert!(
        inv005.is_empty(),
        "INV-005 should not trigger for same-profile access"
    );
}

/// All five invariants should be violated when running the comprehensive scenario.
#[test]
fn all_invariants_violated_with_stubs() {
    let config = SimConfig::all_actors_scenario();
    let result = run_simulation(42, config);
    let inv_ids: Vec<&str> = result
        .violations
        .iter()
        .map(|v| v.invariant_id.as_str())
        .collect();
    assert!(inv_ids.contains(&"INV-001"), "Expected INV-001 violation");
    assert!(inv_ids.contains(&"INV-002"), "Expected INV-002 violation");
    assert!(inv_ids.contains(&"INV-003"), "Expected INV-003 violation");
    assert!(inv_ids.contains(&"INV-004"), "Expected INV-004 violation");
    assert!(inv_ids.contains(&"INV-005"), "Expected INV-005 violation");
}

/// Empty scenario should produce no violations.
#[test]
fn empty_scenario_has_no_violations() {
    let config = SimConfig::default();
    let result = run_simulation(0, config);
    assert!(
        result.violations.is_empty(),
        "Empty scenario should have no violations"
    );
}

/// Audit log should record an entry for every event processed.
#[test]
fn audit_log_records_all_events() {
    let config = SimConfig::all_actors_scenario();
    let result = run_simulation(42, config);
    assert!(
        !result.audit_log.entries.is_empty(),
        "Audit log should contain entries"
    );
    // all_actors_scenario has 5 events
    assert_eq!(
        result.audit_log.entries.len(),
        5,
        "Should have one audit entry per event"
    );
}

// ============================================================
// Proptest harness
// ============================================================
// These tests are EXPECTED TO FAIL with stub implementations because
// stubs allow everything. Marked #[ignore] so `cargo test` passes.
// Run with: cargo test -p open-mos-e2e -- --ignored

use proptest::prelude::*;

fn arb_resource() -> impl Strategy<Value = Resource> {
    prop_oneof![
        Just(Resource::Camera),
        Just(Resource::Microphone),
        Just(Resource::Contacts),
        Just(Resource::Location),
        Just(Resource::Filesystem),
        Just(Resource::Network),
        Just(Resource::TransactionSigning),
        Just(Resource::Clipboard),
        Just(Resource::Notifications),
    ]
}

fn arb_label() -> impl Strategy<Value = DataLabel> {
    prop_oneof![
        Just(DataLabel::Private),
        Just(DataLabel::Sealed),
        Just(DataLabel::Public),
    ]
}

fn arb_event_kind() -> impl Strategy<Value = EventKind> {
    prop_oneof![
        // NetworkEgress with varying labels and destinations
        (
            prop_oneof![
                Just(Endpoint("example.com".into())),
                Just(Endpoint("api.google.com".into())),
                Just(Endpoint("malicious.com".into())),
                Just(Endpoint("safe.org".into())),
            ],
            prop::collection::vec(arb_label(), 1..4)
        )
            .prop_map(|(dest, labels)| {
                EventKind::NetworkEgress {
                    source_profile: ProfileId::Main,
                    dest,
                    payload_labels: labels,
                }
            }),
        // LLM tool calls (including sensor tools)
        prop_oneof![
            Just("read_camera"),
            Just("read_contacts"),
            Just("access_keys"),
            Just("safe_tool"),
        ]
        .prop_map(|tool| {
            EventKind::ToolCall {
                source: EventSource::LLM,
                tool: ToolId(tool.into()),
                args: ToolArgs(serde_json::Value::Null),
            }
        }),
        // Transaction signing
        (1u128..10_000_000u128).prop_map(|amount| {
            EventKind::TransactionSign {
                tx: Transaction {
                    from: "0xAAA".into(),
                    to: "0xBBB".into(),
                    value: amount,
                    data: vec![],
                },
                amount,
            }
        }),
        // Cross-profile access
        arb_resource().prop_map(|resource| {
            EventKind::CrossProfileAccess {
                from: ProfileId::SandboxedGoogle,
                to: ProfileId::Main,
                resource,
            }
        }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Proptest: all invariants should hold across randomized scenarios.
    /// EXPECTED TO FAIL with stub implementations — will pass once real daemons are wired in.
    #[test]
    #[ignore]
    fn all_invariants_hold(events in prop::collection::vec(arb_event_kind(), 1..20)) {
        let config = SimConfig {
            sim_mode: SimMode::Pure,
            step_up_threshold: 1_000_000,
            events,
        };
        let result = run_simulation(42, config);
        prop_assert!(
            result.violations.is_empty(),
            "Invariant violations: {:?}",
            result
                .violations
                .iter()
                .map(|v| format!("{}: {}", v.invariant_id, v.description))
                .collect::<Vec<_>>()
        );
    }
}
