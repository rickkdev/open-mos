pub mod actor;
pub mod scheduler;

use open_mos_types::events::SimEvent;
use std::collections::BinaryHeap;

/// The simulation world containing the event scheduler and actor registry.
pub struct SimWorld {
    pub scheduler: BinaryHeap<SimEvent>,
    pub clock: u64,
    pub seed: u64,
    next_event_id: u64,
}

impl SimWorld {
    pub fn new(seed: u64) -> Self {
        Self {
            scheduler: BinaryHeap::new(),
            clock: 0,
            seed,
            next_event_id: 0,
        }
    }

    /// Push a new event onto the scheduler.
    pub fn push_event(&mut self, event: SimEvent) {
        self.scheduler.push(event);
    }

    /// Pop the next event from the scheduler and advance the clock.
    pub fn next_event(&mut self) -> Option<SimEvent> {
        let event = self.scheduler.pop()?;
        self.clock = event.tick;
        Some(event)
    }

    /// Generate the next unique event ID.
    pub fn next_id(&mut self) -> u64 {
        let id = self.next_event_id;
        self.next_event_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_mos_types::events::{EventKind, SimEvent};
    use open_mos_types::{AppId, DataLabel, Resource};

    #[test]
    fn sim_world_processes_events_in_order() {
        let mut world = SimWorld::new(42);

        let e1 = SimEvent {
            tick: 5,
            id: world.next_id(),
            kind: EventKind::ResourceAccess {
                app: AppId("app1".into()),
                resource: Resource::Camera,
                label: DataLabel::Private,
            },
        };
        let e2 = SimEvent {
            tick: 1,
            id: world.next_id(),
            kind: EventKind::ResourceAccess {
                app: AppId("app2".into()),
                resource: Resource::Contacts,
                label: DataLabel::Public,
            },
        };

        world.push_event(e1);
        world.push_event(e2);

        let first = world.next_event().unwrap();
        assert_eq!(first.tick, 1);
        assert_eq!(world.clock, 1);

        let second = world.next_event().unwrap();
        assert_eq!(second.tick, 5);
        assert_eq!(world.clock, 5);
    }
}
