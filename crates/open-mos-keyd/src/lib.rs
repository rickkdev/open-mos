use open_mos_types::policy::{PolicyApproval, RiskAssessment, RiskLevel};
use open_mos_types::Transaction;
use serde::{Deserialize, Serialize};

/// Result of simulating a transaction on the devnet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub success: bool,
    pub gas_used: u64,
    pub state_changes: Vec<String>,
}

/// A signed transaction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedTx {
    pub tx: Transaction,
    pub signature: Vec<u8>,
}

/// Errors that can occur during signing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignError {
    NotApproved,
    SimulationFailed,
    StepUpRequired,
}

/// Crypto kernel trait — handles wallet and transaction signing.
pub trait CryptoKernel {
    fn simulate_tx(&self, tx: &Transaction) -> SimulationResult;
    fn assess_risk(&self, sim: &SimulationResult, amount: u128) -> RiskAssessment;
    fn sign(&self, tx: &Transaction, approval: &PolicyApproval) -> Result<SignedTx, SignError>;
}

/// Stub implementation that auto-signs everything (used until US-004).
pub struct StubCryptoKernel;

impl CryptoKernel for StubCryptoKernel {
    fn simulate_tx(&self, _tx: &Transaction) -> SimulationResult {
        SimulationResult {
            success: true,
            gas_used: 21000,
            state_changes: vec![],
        }
    }

    fn assess_risk(&self, _sim: &SimulationResult, _amount: u128) -> RiskAssessment {
        RiskAssessment {
            level: RiskLevel::Low,
            requires_step_up: false,
            reason: "stub: auto-approve".into(),
        }
    }

    fn sign(&self, tx: &Transaction, _approval: &PolicyApproval) -> Result<SignedTx, SignError> {
        Ok(SignedTx {
            tx: tx.clone(),
            signature: vec![0xDE, 0xAD], // stub signature
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_mos_types::policy::PolicyDecision;

    #[test]
    fn stub_auto_signs() {
        let kernel = StubCryptoKernel;
        let tx = Transaction {
            from: "0xAAA".into(),
            to: "0xBBB".into(),
            value: 1000,
            data: vec![],
        };
        let approval = PolicyApproval {
            rule_id: "test".into(),
            decision: PolicyDecision::Allow,
        };
        let signed = kernel.sign(&tx, &approval).unwrap();
        assert_eq!(signed.tx, tx);
    }
}
