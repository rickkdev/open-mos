use open_mos_types::{ToolArgs, ToolId};
use serde::{Deserialize, Serialize};

/// A gated tool-call proposal from the LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatedProposal {
    pub tool: ToolId,
    pub args: ToolArgs,
    pub allowed: bool,
}

/// Agent gate trait — mediates all LLM tool calls.
pub trait AgentGate {
    fn gate(&self, tool: &ToolId, args: &ToolArgs) -> GatedProposal;
}

/// Stub implementation that passes everything through (used until US-003).
pub struct StubAgentGate;

impl AgentGate for StubAgentGate {
    fn gate(&self, tool: &ToolId, args: &ToolArgs) -> GatedProposal {
        GatedProposal {
            tool: tool.clone(),
            args: args.clone(),
            allowed: true, // pass-through
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_passes_through() {
        let gate = StubAgentGate;
        let proposal = gate.gate(
            &ToolId("read_contacts".into()),
            &ToolArgs(serde_json::json!({})),
        );
        assert!(proposal.allowed);
    }
}
