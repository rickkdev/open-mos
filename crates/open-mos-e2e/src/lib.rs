//! End-to-end simulation harness for Open MOS.
//!
//! This crate wires together the simulation engine with daemon implementations
//! and provides the `run_simulation` entry point used by invariant tests.

pub use open_mos_sim::SimWorld;

/// Placeholder for the full simulation runner (implemented in US-001).
pub fn run_simulation(seed: u64) -> SimWorld {
    SimWorld::new(seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_creates_world() {
        let world = run_simulation(42);
        assert_eq!(world.seed, 42);
        assert_eq!(world.clock, 0);
    }
}
