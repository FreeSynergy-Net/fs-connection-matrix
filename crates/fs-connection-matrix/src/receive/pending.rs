//! The events that wait for a key, and the list that holds them.
//!
//! Pattern: Memento, part of `MatrixCursor` (the type is spread over `cursor.rs`, `gaps.rs`,
//! `pending.rs`, `given_up.rs` and `apply.rs`): the waiting list is one field of the cursor's
//! snapshot and moves with the batch; `wait_for` changes the cursor, so it is not a pure function.

use serde::{Deserialize, Serialize};

use super::alias::EventAlias;
use super::cursor::MatrixCursor;
use crate::limits::Limits;

/// An event that could not be decrypted, as it arrived.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pending {
    pub(crate) room: String,
    pub(crate) event: String,
    pub(crate) raw: String,
}

impl Pending {
    /// The alias the core knows this event under.
    pub(crate) fn alias(&self) -> EventAlias {
        EventAlias::new(&self.room, &self.event)
    }
}

impl MatrixCursor {
    pub(super) fn pending_bytes(&self) -> usize {
        self.pending.iter().map(|p| p.raw.len()).sum()
    }

    /// Whether this event is a placeholder in the core that still waits for its key.
    pub(crate) fn is_waiting(&self, alias: &EventAlias) -> bool {
        self.pending.iter().any(|p| p.alias() == *alias)
    }

    /// Wait for this event's key too. A replay does not add it twice. Events waiting, and their bytes
    /// together, are bounded by the limits (the cursor is stored with every batch); an older one
    /// stays a placeholder for good (`DESIGN.md`), and one larger than `pending_event_bytes` does
    /// not wait.
    pub(crate) fn wait_for(&mut self, pending: Pending, limits: &Limits) {
        if pending.raw.len() > limits.pending_event_bytes || self.is_waiting(&pending.alias()) {
            return;
        }
        self.pending.push(pending);
        while self.pending.len() > limits.pending_events
            || self.pending_bytes() > limits.pending_bytes
        {
            self.pending.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(event: &str) -> Pending {
        Pending {
            room: "!r:x".into(),
            event: event.into(),
            raw: "{}".into(),
        }
    }

    #[test]
    fn the_list_is_bounded_in_bytes_and_refuses_what_no_event_can_be() {
        let mut c = MatrixCursor::default();
        let big = |e: &str, n| Pending {
            room: "!r:x".into(),
            event: e.into(),
            raw: "x".repeat(n),
        };
        c.wait_for(
            big("$huge", Limits::default().pending_event_bytes + 1),
            &Limits::default(),
        );
        assert_eq!(c.pending, []);
        for i in 0..40 {
            c.wait_for(
                big(&format!("$e{i}"), Limits::default().pending_event_bytes),
                &Limits::default(),
            );
        }
        assert!(c.pending_bytes() <= Limits::default().pending_bytes);
        assert_eq!(c.pending.last().unwrap().event, "$e39", "the newest stays");
    }

    #[test]
    fn the_same_event_id_in_another_room_is_another_event() {
        let mut c = MatrixCursor::default();
        let mut other = pending("$a");
        other.room = "!other:x".into();
        c.wait_for(pending("$a"), &Limits::default());
        c.wait_for(other, &Limits::default());
        assert_eq!(c.pending.len(), 2, "room and event id make the alias");
    }

    #[test]
    fn the_list_is_bounded_and_has_no_doubles() {
        let mut c = MatrixCursor::default();
        c.wait_for(pending("$a"), &Limits::default());
        c.wait_for(pending("$a"), &Limits::default());
        assert_eq!(c.pending.len(), 1);
        for i in 0..2 * Limits::default().pending_events {
            c.wait_for(pending(&format!("$e{i}")), &Limits::default());
        }
        assert_eq!(c.pending.len(), Limits::default().pending_events);
    }
}
