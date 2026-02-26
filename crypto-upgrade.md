# Crypto Upgrade — Parked for Future Phase

## Overview
OS-level transaction signing — private keys live in the OS, not in apps. Every transaction is simulated before signing, risk-assessed, and requires explicit user approval.

## Core Concept
No app ever touches your private keys. The signing happens at the OS level (like Apple Pay). When an app or the AI agent wants to sign a transaction:

1. **Request** — App submits a transaction request to keyd
2. **Simulate** — keyd runs the transaction against a local devnet (Anvil) to see what it actually does
3. **Risk check** — Amount vs threshold, destination allowlist, contract verification
4. **Approval UI** — OS shows the real state diff and asks for confirmation. Big amounts require biometric
5. **Sign** — Only after all checks pass does the OS sign with hardware-backed keys

## Daemon: keyd (Crypto Kernel)
- Key storage abstraction (TEE/secure enclave ready)
- Transaction simulation before signing (dry-run on Anvil devnet, generate state diff)
- Risk rules (amount limits, allowlists, contract verification)
- Step-up authentication (biometric/PIN above configurable threshold)

## Trait Interface
```rust
trait CryptoKernel {
    fn simulate_tx(&self, tx: Transaction) -> SimulationResult;
    fn assess_risk(&self, sim: SimulationResult, amount: u128) -> RiskAssessment;
    fn sign(&self, tx: Transaction, approval: PolicyApproval) -> Result<SignedTx, SignError>;
}
```

## Invariant
**INV-003:** Transaction signing requires explicit user-verified intent. Unsigned/unapproved transactions never produce a valid signature.

## Dependencies
- ethers-rs for Ethereum devnet interaction (Anvil)
- Hardware-backed keystore integration (Android Keystore / TEE)
- Approval UI with biometric support

## When to Revisit
After Phase 1 (privacy + AI agent) is proven on the Android emulator. Crypto signing adds the most value once the policy engine and audit system are solid.
