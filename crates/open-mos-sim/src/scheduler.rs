//! Discrete-event scheduler based on BinaryHeap.
//!
//! The core scheduler is embedded in SimWorld. This module provides
//! helper utilities for building event sequences.

use open_mos_types::events::{EventKind, SimEvent, Tick};

/// Build a SimEvent at a given tick with an ID.
pub fn make_event(tick: Tick, id: u64, kind: EventKind) -> SimEvent {
    SimEvent { tick, id, kind }
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_mos_types::{AppId, DataLabel, Resource};

    #[test]
    fn make_event_works() {
        let event = make_event(
            10,
            0,
            EventKind::ResourceAccess {
                app: AppId("test".into()),
                resource: Resource::Location,
                label: DataLabel::Sealed,
            },
        );
        assert_eq!(event.tick, 10);
        assert_eq!(event.id, 0);
    }
}
