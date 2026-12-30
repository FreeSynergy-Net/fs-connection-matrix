//! [`Names`]: the texts this provider announces about itself, as data.
//!
//! Pattern: none, but not allowed by section 2: a plain value with a default and one check (no
//! pattern of the table fits a settings value). The defaults are what the provider always said.
//! The plain-HTTP-only-for-loopback rule is not here: it is a security floor in code
//! (`MatrixAccount::check_homeserver`).

use serde::{Deserialize, Serialize};

use crate::error::{MatrixError, Result};

/// What the provider calls itself towards the server and the host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Names {
    /// The HTTP user agent of every request.
    pub user_agent: String,
    /// What other clients see as this device's name.
    pub device_name: String,
    /// The capability name given to the host.
    pub capability_name: String,
}

impl Default for Names {
    fn default() -> Self {
        Self {
            user_agent: "FreeSynergy.Messenger".to_owned(),
            device_name: "FreeSynergy.Messenger".to_owned(),
            capability_name: "fs-connection-matrix".to_owned(),
        }
    }
}

impl Names {
    /// Refuse an empty name, and a user agent that is not printable ASCII (it goes into a header).
    pub fn validate(&self) -> Result<()> {
        let printable = |text: &str| text.bytes().all(|b| (0x20..0x7f).contains(&b));
        let fields = [
            ("user_agent", &self.user_agent),
            ("device_name", &self.device_name),
            ("capability_name", &self.capability_name),
        ];
        for (name, text) in fields {
            if text.trim().is_empty() {
                return Err(MatrixError::Config(format!("names: {name} is empty")));
            }
        }
        if !printable(&self.user_agent) {
            return Err(MatrixError::Config(
                "names: user_agent is not printable ASCII".into(),
            ));
        }
        Ok(())
    }
}
