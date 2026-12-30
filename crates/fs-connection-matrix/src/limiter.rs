//! [`Limiter`]: the hook where a base limiter can say no before a request goes out.
//!
//! Pattern: Strategy - the provider asks a `Limiter` before each kind of request and the host may
//! plug in its own; the default (`WithinProfile`) allows everything, as the profile's own numbers
//! already bound the work.

use std::fmt::Debug;

use crate::error::{MatrixError, Result};

/// What the provider is about to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RequestKind {
    /// One `fetch` of the provider.
    Fetch,
    /// One `send`.
    Send,
    /// One encryption plan.
    EncryptionPlan,
    /// One page of `/messages` that reads a gap.
    HistoryPage,
    /// One page of `/messages` that checks for an own join.
    CheckPage,
}

/// Decides whether a request may go out now. Called before the request; `false` fails it with
/// `MatrixError::Limited` and nothing is sent.
pub trait Limiter: Send + Sync + Debug {
    /// Whether this kind of request may go out.
    fn allow(&self, request: &RequestKind) -> bool;
}

/// The default: everything the limits profile allows is allowed.
#[derive(Clone, Copy, Debug, Default)]
pub struct WithinProfile;

impl Limiter for WithinProfile {
    fn allow(&self, _request: &RequestKind) -> bool {
        true
    }
}

/// Ask the limiter; a no is an error that names the kind and nothing else.
pub(crate) fn permit(limiter: &dyn Limiter, request: RequestKind) -> Result<()> {
    if limiter.allow(&request) {
        Ok(())
    } else {
        Err(MatrixError::Limited(format!(
            "{request:?} refused by the limiter"
        )))
    }
}
