//! The rules over a [`Limits`] profile: floors, ceilings, and no zero.
//!
//! Pattern: Specification - `validate` holds every rule of the profile and all must pass; each rule
//! is a pure predicate over one named field and the shipped value. A security field may be anything
//! from 1 up to the shipped value (stricter only); a tunable field has its own range.

use std::time::Duration;

use crate::error::{MatrixError, Result};
use crate::limits::Limits;

/// How far a field may move from the shipped value.
#[derive(Clone, Copy)]
enum Range {
    /// `1..=` the shipped value: a profile may only be stricter.
    Stricter,
    /// `1..=max`, either side of the shipped value.
    Tunable(u64),
}

/// One field: its name, its value, and its rule.
type Entry = (&'static str, u64, Range);

impl Limits {
    fn entries(&self) -> [Entry; 21] {
        use Range::{Stricter, Tunable};
        let as_u64 = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        [
            (
                "requests_per_call",
                u64::from(self.requests_per_call),
                Stricter,
            ),
            (
                "requests_per_operation",
                u64::from(self.requests_per_operation),
                Stricter,
            ),
            ("retries", as_u64(self.retries), Stricter),
            (
                "retry_time_factor",
                u64::from(self.retry_time_factor),
                Stricter,
            ),
            ("events_per_fetch", as_u64(self.events_per_fetch), Stricter),
            ("pages_per_fetch", as_u64(self.pages_per_fetch), Stricter),
            (
                "empty_pages_per_fetch",
                as_u64(self.empty_pages_per_fetch),
                Stricter,
            ),
            ("page_size", u64::from(self.page_size), Tunable(1000)),
            (
                "check_page_size",
                u64::from(self.check_page_size),
                Tunable(1000),
            ),
            ("pending_events", as_u64(self.pending_events), Stricter),
            ("pending_bytes", as_u64(self.pending_bytes), Stricter),
            (
                "pending_event_bytes",
                as_u64(self.pending_event_bytes),
                Stricter,
            ),
            ("room_checks", as_u64(self.room_checks), Stricter),
            ("gaps_per_room", as_u64(self.gaps_per_room), Stricter),
            ("given_up_rooms", as_u64(self.given_up_rooms), Stricter),
            ("away_rooms", as_u64(self.away_rooms), Stricter),
            ("members_checked", as_u64(self.members_checked), Stricter),
            ("echo_memory", as_u64(self.echo_memory), Tunable(1_048_576)),
            ("journal_fold", self.journal_fold, Tunable(1_000_000)),
            (
                "default_timeline_limit",
                u64::from(self.default_timeline_limit),
                Tunable(1000),
            ),
            (
                "default_request_timeout_milliseconds",
                self.default_request_timeout_milliseconds,
                Tunable(3_600_000),
            ),
        ]
    }

    /// Refuse a profile that loosens a security floor, leaves a tunable range, or holds a zero. The
    /// error names the field and its bounds, never more.
    pub fn validate(&self) -> Result<()> {
        let shipped = Self::default().entries();
        for (entry, base) in self.entries().into_iter().zip(shipped) {
            let (name, value, range) = entry;
            let max = match range {
                Range::Stricter => base.1,
                Range::Tunable(max) => max,
            };
            if value == 0 || value > max {
                let why = format!("limits: {name} is {value}, allowed is 1 to {max}");
                return Err(MatrixError::Config(why));
            }
        }
        if self.pending_event_bytes > self.pending_bytes {
            let why = "limits: pending_event_bytes is more than pending_bytes";
            return Err(MatrixError::Config(why.to_owned()));
        }
        Ok(())
    }

    /// Read a profile from JSON (fields left out keep the shipped value) and validate it.
    pub fn from_json(text: &str) -> Result<Self> {
        let limits: Self = serde_json::from_str(text).map_err(|e| {
            MatrixError::Config(format!("limits: {}", crate::error::where_json_failed(&e)))
        })?;
        limits.validate()?;
        Ok(limits)
    }

    /// The default time one request may take.
    pub fn default_request_timeout(&self) -> Duration {
        Duration::from_millis(self.default_request_timeout_milliseconds)
    }
}
