//! Planning gaps without letting them pile up.
//!
//! Pattern: Memento, part of `MatrixCursor` (the type is spread over `cursor.rs`, `gaps.rs`, `pending.rs`, `given_up.rs` and `apply.rs`): `plan_gap(&mut self)` changes the cursor, the snapshot of where
//! the provider stands, so this is not a group of pure functions. A
//! gap of a room that touches an open one is joined to it, and a room never keeps more than
//! `Limits::gaps_per_room` (eight is a guess; an honest server needs one or two): the oldest two are then made one, which covers both and everything between
//! them. Nothing is dropped; a hostile server only makes the one gap read again, never the cursor grow.
//! This relies on the list holding a room's gaps oldest first, which is the order they are planned in.

use super::cursor::{Gap, MatrixCursor};
use super::given_up::Why;
use crate::limits::Limits;

impl MatrixCursor {
    /// Read this later, unless that is already planned or an open gap of the room ends where this
    /// one starts (the two become one). A check is kept apart: see `plan_check`.
    pub(crate) fn plan_gap(&mut self, gap: Gap, limits: &Limits) {
        if gap.check.is_some() {
            self.plan_check(gap, limits);
            return;
        }
        if self.gaps.contains(&gap) {
            return;
        }
        let touching = gap.to.as_ref().and_then(|to| {
            let same = |g: &&mut Gap| {
                g.room == gap.room && g.check.is_none() && g.from == *to && g.skip == 0
            };
            self.gaps.iter_mut().find(same)
        });
        if let Some(old) = touching {
            old.from = gap.from;
            return;
        }
        let room = gap.room.clone();
        self.gaps.push(gap);
        let of_room = |g: &Gap| g.room == room && g.check.is_none();
        while self.gaps.iter().filter(|g| of_room(g)).count() > limits.gaps_per_room {
            let mut at = (0..self.gaps.len()).filter(|i| of_room(&self.gaps[*i]));
            let (older, newer) = (at.next().unwrap_or(0), at.next().unwrap_or(0));
            let newer = self.gaps.remove(newer);
            let kept = &mut self.gaps[older];
            kept.from = newer.from;
            kept.skip = newer.skip;
        }
    }

    /// Plan this gap if there is one.
    pub(crate) fn plan_gap_if(&mut self, gap: Option<Gap>, limits: &Limits) {
        if let Some(gap) = gap {
            self.plan_gap(gap, limits);
        }
    }

    /// A room has at most one check: it asks about the whole stretch from the newest start to the
    /// oldest end. At most `Limits::room_checks` in all (a flood of invitations is named, not kept); past
    /// that the oldest is given up by name.
    fn plan_check(&mut self, gap: Gap, limits: &Limits) {
        let open = self
            .gaps
            .iter_mut()
            .find(|g| g.room == gap.room && g.check.is_some());
        if let Some(old) = open {
            old.from = gap.from;
            old.check = gap.check;
            old.skip = 0;
            return;
        }
        let is_check = |g: &Gap| g.check.is_some();
        if self.gaps.iter().filter(|g| is_check(g)).count() >= limits.room_checks
            && let Some(oldest) = self.gaps.iter().position(is_check)
        {
            let dropped = self.gaps.remove(oldest);
            self.give_up(dropped, Why::Overflow, limits);
        }
        self.gaps.push(gap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap(room: &str, from: &str, to: Option<&str>) -> Gap {
        Gap::new(room.into(), from.into(), to.map(Into::into))
    }

    #[test]
    fn a_double_is_not_planned_twice() {
        let mut c = MatrixCursor::default();
        c.plan_gap(gap("!r:x", "b", Some("a")), &Limits::default());
        c.plan_gap(gap("!r:x", "b", Some("a")), &Limits::default());
        assert_eq!(c.gaps.len(), 1);
    }

    #[test]
    fn a_gap_that_ends_where_an_open_one_starts_joins_it() {
        let mut c = MatrixCursor::default();
        c.plan_gap(gap("!r:x", "b", Some("a")), &Limits::default());
        c.plan_gap(gap("!r:x", "c", Some("b")), &Limits::default());
        assert_eq!(c.gaps, [gap("!r:x", "c", Some("a"))]);
    }

    #[test]
    fn another_room_is_not_joined() {
        let mut c = MatrixCursor::default();
        c.plan_gap(gap("!r:x", "b", Some("a")), &Limits::default());
        c.plan_gap(gap("!s:x", "c", Some("b")), &Limits::default());
        assert_eq!(c.gaps.len(), 2);
    }

    #[test]
    fn a_room_keeps_at_most_the_limit_and_the_whole_range_stays_covered() {
        let mut c = MatrixCursor::default();
        c.plan_gap(gap("!s:x", "z", None), &Limits::default());
        for i in 0..50 {
            // Disjoint, newest last: a start is never the end of another.
            c.plan_gap(
                gap("!r:x", &format!("f{i}"), Some(&format!("t{i}"))),
                &Limits::default(),
            );
        }
        let mine: Vec<_> = c.gaps.iter().filter(|g| g.room == "!r:x").collect();
        assert_eq!(mine.len(), Limits::default().gaps_per_room);
        assert_eq!(c.gaps.iter().filter(|g| g.room == "!s:x").count(), 1);
        assert_eq!(mine[0].to.as_deref(), Some("t0"), "the oldest end stays");
        assert_eq!(
            mine[Limits::default().gaps_per_room - 1].from,
            "f49",
            "the newest start stays"
        );
    }

    fn check(room: &str, origin: &str, to: Option<&str>) -> Gap {
        let mut g = gap(room, origin, to);
        g.check = Some(super::super::cursor::CheckOf {
            origin: origin.into(),
        });
        g
    }

    #[test]
    fn a_room_has_one_check_with_the_newest_origin_and_the_oldest_end() {
        let mut c = MatrixCursor::default();
        c.plan_gap(check("!r:x", "n1", Some("p1")), &Limits::default());
        c.plan_gap(check("!r:x", "n2", Some("p2")), &Limits::default());
        assert_eq!(c.gaps, [check("!r:x", "n2", Some("p1"))]);
    }

    #[test]
    fn a_check_and_a_read_never_join() {
        let mut c = MatrixCursor::default();
        c.plan_gap(gap("!r:x", "b", Some("a")), &Limits::default());
        c.plan_gap(check("!r:x", "c", Some("b")), &Limits::default());
        assert_eq!(c.gaps.len(), 2);
        c.plan_gap(gap("!r:x", "d", Some("c")), &Limits::default());
        assert_eq!(c.gaps.len(), 3, "a read does not join a check either");
    }

    #[test]
    fn checks_are_bounded_and_the_overflow_is_named() {
        let mut c = MatrixCursor::default();
        for i in 0..Limits::default().room_checks + 10 {
            c.plan_gap(
                check(&format!("!r{i}:x"), "n", Some("p")),
                &Limits::default(),
            );
        }
        assert_eq!(
            c.gaps.iter().filter(|g| g.check.is_some()).count(),
            Limits::default().room_checks
        );
        assert_eq!(c.given_up.len(), 10, "{:?}", c.given_up);
        assert!(
            c.given_up
                .iter()
                .all(|g| g.why == super::super::given_up::Why::Overflow)
        );
    }
}
