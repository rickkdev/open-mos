pub mod events;
pub mod policy;

use serde::{Deserialize, Serialize};
use std::fmt;

/// Unique identifier for an application.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AppId(pub String);

/// Unique identifier for a tool.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolId(pub String);

/// Arguments passed to a tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolArgs(pub serde_json::Value);

/// Unique identifier for a profile (main vs sandboxed).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProfileId {
    Main,
    SandboxedGoogle,
}

/// Resources that can be accessed by apps.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Resource {
    Camera,
    Microphone,
    Contacts,
    Location,
    Filesystem,
    Network,
    TransactionSigning,
    Clipboard,
    Notifications,
}

/// Data sensitivity labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataLabel {
    Private,
    Sealed,
    Public,
}

/// Network endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Endpoint(pub String);

impl Endpoint {
    pub fn is_google(&self) -> bool {
        let domain = self.0.to_lowercase();
        domain.contains("google.com")
            || domain.contains("googleapis.com")
            || domain.contains("gstatic.com")
            || domain.contains("android.com")
    }
}

/// Simulation mode for Google compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimMode {
    Pure,
    SandboxedGoogle,
}

/// A simplified transaction for simulation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub value: u128,
    pub data: Vec<u8>,
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_detects_google() {
        assert!(Endpoint("www.google.com".into()).is_google());
        assert!(Endpoint("apis.googleapis.com".into()).is_google());
        assert!(!Endpoint("example.com".into()).is_google());
    }
}
