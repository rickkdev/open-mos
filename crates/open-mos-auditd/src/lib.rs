use open_mos_types::policy::PolicyDecision;
use serde::{Deserialize, Serialize};

/// An entry in the audit log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: u64,
    pub event_type: String,
    pub decision: PolicyDecision,
    pub details: String,
}

/// The audit report containing all entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub entries: Vec<AuditEntry>,
}

/// Chain verification error.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainViolation {
    pub index: usize,
    pub reason: String,
}

/// Audit log trait — tamper-evident event logging.
pub trait AuditLog {
    fn record(&mut self, entry: AuditEntry) -> u64;
    fn export(&self) -> AuditReport;
    fn verify_chain(&self) -> Result<(), ChainViolation>;
}

/// Stub implementation that stores entries in a Vec (used until US-006).
pub struct StubAuditLog {
    entries: Vec<AuditEntry>,
    next_id: u64,
}

impl StubAuditLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 0,
        }
    }
}

impl Default for StubAuditLog {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditLog for StubAuditLog {
    fn record(&mut self, mut entry: AuditEntry) -> u64 {
        let id = self.next_id;
        entry.id = id;
        self.next_id += 1;
        self.entries.push(entry);
        id
    }

    fn export(&self) -> AuditReport {
        AuditReport {
            entries: self.entries.clone(),
        }
    }

    fn verify_chain(&self) -> Result<(), ChainViolation> {
        Ok(()) // stub: always valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_records_and_exports() {
        let mut log = StubAuditLog::new();
        log.record(AuditEntry {
            id: 0,
            event_type: "test".into(),
            decision: PolicyDecision::Allow,
            details: "test entry".into(),
        });
        let report = log.export();
        assert_eq!(report.entries.len(), 1);
        assert!(log.verify_chain().is_ok());
    }
}
