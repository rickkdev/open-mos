use open_mos_types::policy::PolicyDecision;
use open_mos_types::{AppId, DataLabel, Endpoint, ProfileId, Resource};

/// Privacy broker trait — central data mediation layer.
pub trait PrivacyBroker {
    fn evaluate(&self, app: &AppId, resource: &Resource, label: DataLabel) -> PolicyDecision;
    fn check_egress(&self, dest: &Endpoint, labels: &[DataLabel]) -> bool;
    fn check_bridge(&self, from: &ProfileId, to: &ProfileId, resource: &Resource) -> bool;
}

/// Stub implementation that allows everything (used until US-002).
pub struct StubPrivacyBroker;

impl PrivacyBroker for StubPrivacyBroker {
    fn evaluate(&self, _app: &AppId, _resource: &Resource, _label: DataLabel) -> PolicyDecision {
        PolicyDecision::Allow
    }

    fn check_egress(&self, _dest: &Endpoint, _labels: &[DataLabel]) -> bool {
        true // allow all
    }

    fn check_bridge(&self, _from: &ProfileId, _to: &ProfileId, _resource: &Resource) -> bool {
        true // allow all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_allows_everything() {
        let broker = StubPrivacyBroker;
        assert_eq!(
            broker.evaluate(
                &AppId("app".into()),
                &Resource::Contacts,
                DataLabel::Private
            ),
            PolicyDecision::Allow
        );
        assert!(broker.check_egress(&Endpoint("example.com".into()), &[DataLabel::Private]));
        assert!(broker.check_bridge(
            &ProfileId::Main,
            &ProfileId::SandboxedGoogle,
            &Resource::Contacts
        ));
    }
}
