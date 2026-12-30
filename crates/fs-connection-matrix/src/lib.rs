//! `fs-connection-matrix`: the Matrix provider of FreeSynergy.Messenger.
//!
//! [`MatrixProvider`] implements the core's `Provider` trait over `matrix-sdk`. It sends only into
//! encrypted rooms and marks an incoming message `megolm` only if decryption really happened. The SDK's
//! stores live in an encrypted `fs-objects`, in pure Rust, not in SQLite. See `DESIGN.md` of this crate.
//!
//! Pattern: none (this file only declares modules and re-exports the public API; no logic, section 3
//! of the coding rules).

// matrix-sdk 0.21: the deep `sync` future needs a higher limit to prove `Send`.
#![recursion_limit = "256"]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// As in fs-message: every fallible fn returns the crate `Result`, documented once on the error.
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions
)]

mod error;
mod limiter;
mod limits;
mod limits_check;
#[cfg(test)]
mod limits_tests;
mod names;
mod provider;
mod receive;
mod secret;
pub mod store;

pub use error::{MatrixError, StoreFail};
pub use limiter::{Limiter, RequestKind, WithinProfile};
pub use limits::Limits;
pub use names::Names;
pub use provider::{Invite, MatrixAccount, MatrixProvider};
pub use receive::{EventAlias, SCHEME_EVENT, SCHEME_ROOM, UNDECRYPTED_MARK};
pub use secret::{Password, SecretText};
