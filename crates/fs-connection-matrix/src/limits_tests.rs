//! Rows for the limits profile, the names and the limiter hook.
//!
//! Pattern: none (test rows only).

use std::time::Duration;

use crate::limiter::{Limiter, RequestKind, WithinProfile, permit};
use crate::limits::Limits;
use crate::names::Names;
use crate::provider::MatrixAccount;
use crate::receive::{Gap, MatrixCursor, Pending};

#[test]
fn the_default_profile_is_every_constant_the_code_had() {
    let l = Limits::default();
    let rows = [
        (u64::from(l.requests_per_call), 8),
        (u64::from(l.requests_per_operation), 16),
        (l.retries as u64, 3),
        (u64::from(l.retry_time_factor), 4),
        (l.events_per_fetch as u64, 500),
        (l.pages_per_fetch as u64, 20),
        (l.empty_pages_per_fetch as u64, 8),
        (u64::from(l.page_size), 100),
        (u64::from(l.check_page_size), 100),
        (l.pending_events as u64, 256),
        (l.pending_bytes as u64, 1024 * 1024),
        (l.pending_event_bytes as u64, 64 * 1024),
        (l.room_checks as u64, 64),
        (l.gaps_per_room as u64, 8),
        (l.given_up_rooms as u64, 32),
        (l.away_rooms as u64, 256),
        (l.members_checked as u64, 500),
        (l.echo_memory as u64, 4096),
        (l.journal_fold, 512),
        (u64::from(l.default_timeline_limit), 100),
        (l.default_request_timeout_milliseconds, 30_000),
    ];
    for (i, (have, old)) in rows.into_iter().enumerate() {
        assert_eq!(have, old, "row {i}");
    }
    assert!(l.validate().is_ok());
    let account = MatrixAccount::new("https://x.example", "@a:x");
    assert_eq!(account.timeline_limit, 100);
    assert_eq!(account.request_timeout, Duration::from_secs(30));
    assert_eq!(account.limits, l);
}

#[test]
fn a_stricter_profile_is_accepted_and_applied() {
    let strict = Limits {
        pending_events: 2,
        members_checked: 10,
        default_request_timeout_milliseconds: 5_000,
        ..Limits::default()
    };
    let account = MatrixAccount::new("https://x.example", "@a:x")
        .with_limits(strict.clone())
        .unwrap();
    assert_eq!(account.limits, strict);
    assert_eq!(account.request_timeout, Duration::from_secs(5));

    let mut cursor = MatrixCursor::default();
    for i in 0..5 {
        let pending = Pending {
            room: "!r:x".into(),
            event: format!("$e{i}"),
            raw: "{}".into(),
        };
        cursor.wait_for(pending, &strict);
    }
    assert_eq!(cursor.pending.len(), 2);
}

#[test]
fn a_profile_looser_than_a_floor_is_refused() {
    let looser = [
        Limits {
            retries: 4,
            ..Limits::default()
        },
        Limits {
            pending_bytes: 2 * 1024 * 1024,
            ..Limits::default()
        },
        Limits {
            members_checked: 501,
            ..Limits::default()
        },
        Limits {
            requests_per_call: 9,
            ..Limits::default()
        },
        Limits {
            events_per_fetch: 501,
            ..Limits::default()
        },
        Limits {
            page_size: 1001,
            ..Limits::default()
        },
    ];
    for profile in looser {
        let account = MatrixAccount::new("https://x.example", "@a:x");
        assert!(account.with_limits(profile).is_err());
    }
    let over_event = Limits {
        pending_bytes: 1000,
        ..Limits::default()
    };
    assert!(
        over_event.validate().is_err(),
        "an event may not be bigger than the whole list"
    );
}

#[test]
fn a_zero_is_refused() {
    for profile in [
        Limits {
            page_size: 0,
            ..Limits::default()
        },
        Limits {
            check_page_size: 0,
            ..Limits::default()
        },
        Limits {
            journal_fold: 0,
            ..Limits::default()
        },
        Limits {
            gaps_per_room: 0,
            ..Limits::default()
        },
        Limits {
            default_request_timeout_milliseconds: 0,
            ..Limits::default()
        },
    ] {
        let why = profile.validate().unwrap_err().to_string();
        assert!(why.contains("limits:"), "{why}");
    }
}

#[test]
fn json_fills_what_it_names_and_refuses_the_rest() {
    let l = Limits::from_json(r#"{"retries": 1, "page_size": 50}"#).unwrap();
    assert_eq!((l.retries, l.page_size, l.room_checks), (1, 50, 64));
    assert!(Limits::from_json(r#"{"retries": 9}"#).is_err());
    assert!(
        Limits::from_json(r#"{"retry": 1}"#).is_err(),
        "an unknown field"
    );
    assert!(Limits::from_json("nonsense").is_err());
}

#[derive(Debug)]
struct Deny;

impl Limiter for Deny {
    fn allow(&self, request: &RequestKind) -> bool {
        *request != RequestKind::Send
    }
}

#[test]
fn the_limiter_can_veto_and_the_default_allows() {
    assert!(permit(&WithinProfile, RequestKind::Send).is_ok());
    assert!(permit(&Deny, RequestKind::Fetch).is_ok());
    let refused = permit(&Deny, RequestKind::Send).unwrap_err();
    assert!(
        matches!(refused, crate::MatrixError::Limited(_)),
        "{refused}"
    );
}

#[test]
fn the_loopback_floor_is_code_and_no_profile_or_name_moves_it() {
    let loosest = Limits::default();
    let account = MatrixAccount::new("http://example.org", "@a:x")
        .with_limits(loosest)
        .unwrap()
        .with_names(Names::default())
        .unwrap();
    assert!(account.check_homeserver().is_err());
    for ok in [
        "http://localhost:8008",
        "http://127.0.0.1",
        "http://[::1]:8008",
    ] {
        assert!(
            MatrixAccount::new(ok, "@a:x").check_homeserver().is_ok(),
            "{ok}"
        );
    }
}

#[test]
fn names_default_to_what_the_provider_always_said_and_refuse_nonsense() {
    let names = Names::default();
    assert_eq!(names.user_agent, "FreeSynergy.Messenger");
    assert_eq!(names.device_name, "FreeSynergy.Messenger");
    assert_eq!(names.capability_name, "fs-connection-matrix");
    assert!(names.validate().is_ok());
    let empty = Names {
        capability_name: " ".into(),
        ..Names::default()
    };
    assert!(empty.validate().is_err());
    let header = Names {
        user_agent: "a\r\nb".into(),
        ..Names::default()
    };
    assert!(header.validate().is_err());
}

#[test]
fn a_gap_is_planned_under_the_profile_it_is_given() {
    let tight = Limits {
        gaps_per_room: 1,
        ..Limits::default()
    };
    let mut cursor = MatrixCursor::default();
    for i in 0..4 {
        let gap = Gap::new("!r:x".into(), format!("f{i}"), Some(format!("t{i}")));
        cursor.plan_gap(gap, &tight);
    }
    assert_eq!(cursor.gaps.len(), 1);
}
