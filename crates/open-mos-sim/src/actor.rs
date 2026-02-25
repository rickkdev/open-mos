//! Actor trait and mock implementations for the simulation.

use open_mos_types::events::SimEvent;

/// Trait for actors that participate in the simulation.
pub trait Actor {
    /// Handle an event and optionally produce new events.
    fn handle_event(&mut self, event: &SimEvent) -> Vec<SimEvent>;

    /// Return the actor's name for debugging.
    fn name(&self) -> &str;
}

/// A mock application actor that generates resource access events.
pub struct MockApp {
    pub name: String,
}

impl Actor for MockApp {
    fn handle_event(&mut self, _event: &SimEvent) -> Vec<SimEvent> {
        vec![]
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// A mock LLM actor that generates tool call proposals.
pub struct MockLLM;

impl Actor for MockLLM {
    fn handle_event(&mut self, _event: &SimEvent) -> Vec<SimEvent> {
        vec![]
    }

    fn name(&self) -> &str {
        "MockLLM"
    }
}

/// A mock network sink that receives egress events.
pub struct MockNetwork;

impl Actor for MockNetwork {
    fn handle_event(&mut self, _event: &SimEvent) -> Vec<SimEvent> {
        vec![]
    }

    fn name(&self) -> &str {
        "MockNetwork"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_actors_have_names() {
        let app = MockApp {
            name: "TestApp".into(),
        };
        assert_eq!(app.name(), "TestApp");
        assert_eq!(MockLLM.name(), "MockLLM");
        assert_eq!(MockNetwork.name(), "MockNetwork");
    }
}
