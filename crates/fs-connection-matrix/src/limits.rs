//! [`Limits`]: every fixed number of the provider as named data, read once at start.
//!
//! Pattern: Specification, for `Limits::validate` (in `limits_check.rs`): the profile is a plain
//! value, and the rules over it are pure predicates. `Default` is the shipped profile and changes no
//! behaviour. The host fills the profile from its settings object (any serde format; `from_json` is
//! the one loader this crate brings, as it already holds `serde_json`) and hands it to
//! `MatrixAccount::with_limits`, which refuses a profile that loosens a security floor.
//! Two kinds of field: a *security* field bounds the work a hostile server or a flood can force, so
//! a profile may only be stricter than the shipped value; a *tunable* field has its own documented
//! range. Zero is refused for all of them: each is a count, a size or a divisor.

use serde::{Deserialize, Serialize};

/// The limits profile. Fields are `u32`/`u64`/`usize` counts or sizes, named with their unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// Security: requests one call into the SDK may make (the call's end is this times the request
    /// timeout). Sending shares keys first, so it is more than one.
    pub requests_per_call: u32,
    /// Security: requests a whole `send` or plan may make, over all its calls.
    pub requests_per_operation: u32,
    /// Security: how many times a failed request is tried again.
    pub retries: usize,
    /// Security: how long retrying may go on, as a multiple of the request timeout.
    pub retry_time_factor: u32,
    /// Security: events read through `/messages` in one fetch; reaching it says `more`.
    pub events_per_fetch: usize,
    /// Security: pages of `/messages` read in one fetch (also costs of checks).
    pub pages_per_fetch: usize,
    /// Security: empty pages that carry an `end`, per fetch; a server that sends them for ever stops here.
    pub empty_pages_per_fetch: usize,
    /// Tunable, `1..=1000`: events asked for per page of a gap read (`limit` is only a request).
    pub page_size: u32,
    /// Tunable, `1..=1000`: events asked for per page of a check.
    pub check_page_size: u32,
    /// Security: events waiting for a key, at most.
    pub pending_events: usize,
    /// Security: the bytes of all waiting events together.
    pub pending_bytes: usize,
    /// Security: the bytes of one waiting event; a larger one does not wait (the specification's
    /// limit for an event is 64 KiB).
    pub pending_event_bytes: usize,
    /// Security: checks ("did we ever join?") in all, one per room.
    pub room_checks: usize,
    /// Security: open gaps per room; the oldest two are then made one.
    pub gaps_per_room: usize,
    /// Security: given-up rooms the cursor names, the newest stay.
    pub given_up_rooms: usize,
    /// Security: rooms we were in once and are not now; the oldest become unknown again.
    pub away_rooms: usize,
    /// Security: members whose devices one check looks at; a larger room is not sent into.
    pub members_checked: usize,
    /// Tunable, `1..=1_048_576`: events sent by this process that are remembered, against echoes.
    pub echo_memory: usize,
    /// Tunable, `1..=1_000_000`: segments of a journal written before they are folded.
    pub journal_fold: u64,
    /// Tunable, `1..=1000`: default timeline events per room in one `/sync` of an account.
    pub default_timeline_limit: u32,
    /// Tunable, `1..=3_600_000`: default time one request may take, in milliseconds.
    pub default_request_timeout_milliseconds: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            requests_per_call: 8,
            requests_per_operation: 16,
            retries: 3,
            retry_time_factor: 4,
            events_per_fetch: 500,
            pages_per_fetch: 20,
            empty_pages_per_fetch: 8,
            page_size: 100,
            check_page_size: 100,
            pending_events: 256,
            pending_bytes: 1024 * 1024,
            pending_event_bytes: 65_536,
            room_checks: 64,
            gaps_per_room: 8,
            given_up_rooms: 32,
            away_rooms: 256,
            members_checked: 500,
            echo_memory: 4096,
            journal_fold: 512,
            default_timeline_limit: 100,
            default_request_timeout_milliseconds: 30_000,
        }
    }
}
