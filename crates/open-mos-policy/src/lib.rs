use open_mos_types::policy::{PolicyDecision, PolicyRule};

/// Policy engine trait — evaluates rules against actions.
pub trait PolicyEngine {
    fn evaluate_rule(&self, rule: &PolicyRule) -> PolicyDecision;
}

/// Stub policy engine that allows everything.
pub struct StubPolicyEngine;

impl PolicyEngine for StubPolicyEngine {
    fn evaluate_rule(&self, _rule: &PolicyRule) -> PolicyDecision {
        PolicyDecision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_allows_all() {
        let engine = StubPolicyEngine;
        let rule = PolicyRule {
            id: "test".into(),
            description: "test rule".into(),
        };
        assert_eq!(engine.evaluate_rule(&rule), PolicyDecision::Allow);
    }
}
