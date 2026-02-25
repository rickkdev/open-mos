use crate::{AppId, DataLabel, Endpoint, ProfileId, Resource, ToolArgs, ToolId};
use serde::{Deserialize, Serialize};

/// Simulation tick (discrete time unit).
pub type Tick = u64;

/// A discrete event in the simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEvent {
    pub tick: Tick,
    pub id: u64,
    pub kind: EventKind,
}

impl Eq for SimEvent {}

impl PartialEq for SimEvent {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Ord for SimEvent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Reverse ordering for min-heap behavior with BinaryHeap (which is a max-heap).
        other.tick.cmp(&self.tick).then(other.id.cmp(&self.id))
    }
}

impl PartialOrd for SimEvent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The kind of event that can occur in the simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventKind {
    ResourceAccess {
        app: AppId,
        resource: Resource,
        label: DataLabel,
    },
    ToolCall {
        source: EventSource,
        tool: ToolId,
        args: ToolArgs,
    },
    TransactionSign {
        tx: crate::Transaction,
        amount: u128,
    },
    NetworkEgress {
        source_profile: ProfileId,
        dest: Endpoint,
        payload_labels: Vec<DataLabel>,
    },
    CrossProfileAccess {
        from: ProfileId,
        to: ProfileId,
        resource: Resource,
    },
}

/// Source of a tool call event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventSource {
    LLM,
    App(AppId),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_events_ordered_by_tick() {
        let e1 = SimEvent {
            tick: 1,
            id: 0,
            kind: EventKind::ResourceAccess {
                app: AppId("a".into()),
                resource: Resource::Camera,
                label: DataLabel::Private,
            },
        };
        let e2 = SimEvent {
            tick: 2,
            id: 1,
            kind: EventKind::ResourceAccess {
                app: AppId("b".into()),
                resource: Resource::Contacts,
                label: DataLabel::Public,
            },
        };
        // In a BinaryHeap, e1 should come first (lower tick = higher priority).
        assert!(e1 > e2); // reversed for min-heap
    }
}
