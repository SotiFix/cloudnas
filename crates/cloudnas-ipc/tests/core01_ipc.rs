//! CORE-01 IPC tests: frame bounds, strict layout, operation allowlist, peer
//! allowlist with no implicit root trust, and replay refusal.

use cloudnas_ipc::{
    check_peer, parse_frame, FrameError, Operation, PeerCred, PeerDenial, ReplayLedger,
    MAX_FRAME_BYTES, MAX_REQUEST_ID_LEN,
};

fn frame(id: &str, op: &str) -> Vec<u8> {
    format!("version=1\nrequest_id={id}\noperation={op}\nend=1\n").into_bytes()
}

#[test]
fn well_formed_frame_parses() {
    let req = parse_frame(&frame("req-001", "Inventory")).expect("valid");
    assert_eq!(req.request_id, "req-001");
    assert_eq!(req.operation, Operation::Inventory);
}

#[test]
fn frame_without_trailing_newline_is_accepted_and_missing_end_is_not() {
    let bytes = b"version=1\nrequest_id=a1\noperation=Health\nend=1";
    assert!(parse_frame(bytes).is_ok());
    let truncated = b"version=1\nrequest_id=a1\noperation=Health\n";
    assert_eq!(parse_frame(truncated), Err(FrameError::Malformed));
}

#[test]
fn oversized_frame_is_refused_before_parsing() {
    let mut big = frame("a", "Health");
    big.resize(MAX_FRAME_BYTES + 1, b' ');
    assert_eq!(
        parse_frame(&big),
        Err(FrameError::TooLarge {
            limit: MAX_FRAME_BYTES
        })
    );
}

#[test]
fn non_utf8_and_wrong_layout_are_refused() {
    assert_eq!(parse_frame(&[0xff, 0xfe, 0x00]), Err(FrameError::NotUtf8));
    assert_eq!(
        parse_frame(b"request_id=a\nversion=1\noperation=Health\nend=1\n"),
        Err(FrameError::Malformed),
        "key order is fixed"
    );
    assert_eq!(
        parse_frame(b"version=1\nrequest_id=a\noperation=Health\nend=1\nextra=x\n"),
        Err(FrameError::Malformed),
        "extra keys are refused"
    );
}

#[test]
fn unsupported_version_is_refused() {
    let bytes = b"version=2\nrequest_id=a\noperation=Health\nend=1\n";
    assert_eq!(parse_frame(bytes), Err(FrameError::UnsupportedVersion(2)));
}

#[test]
fn request_id_must_be_short_and_plain() {
    assert_eq!(
        parse_frame(&frame("", "Health")),
        Err(FrameError::InvalidRequestId)
    );
    assert_eq!(
        parse_frame(&frame("a;rm", "Health")),
        Err(FrameError::InvalidRequestId)
    );
    let long = "a".repeat(MAX_REQUEST_ID_LEN + 1);
    assert_eq!(
        parse_frame(&frame(&long, "Health")),
        Err(FrameError::InvalidRequestId)
    );
}

#[test]
fn operations_outside_the_allowlist_are_refused() {
    assert_eq!(
        parse_frame(&frame("a", "Exec")),
        Err(FrameError::UnknownOperation)
    );
    assert_eq!(
        parse_frame(&frame("a", "sh -c id")),
        Err(FrameError::UnknownOperation)
    );
    assert_eq!(
        parse_frame(&frame("a", "inventory")),
        Err(FrameError::UnknownOperation),
        "names are case sensitive"
    );
}

#[test]
fn peer_must_be_on_the_explicit_allowlist_and_root_is_not_implicit() {
    let agent = PeerCred {
        uid: 900,
        gid: 900,
        pid: 1234,
    };
    let root = PeerCred {
        uid: 0,
        gid: 0,
        pid: 1,
    };
    let stranger = PeerCred {
        uid: 1000,
        gid: 1000,
        pid: 4321,
    };
    assert_eq!(check_peer(agent, &[900]), Ok(()));
    assert_eq!(check_peer(root, &[900]), Err(PeerDenial::NotAllowed));
    assert_eq!(check_peer(stranger, &[900]), Err(PeerDenial::NotAllowed));
    assert_eq!(check_peer(agent, &[]), Err(PeerDenial::NotAllowed));
}

#[test]
fn impossible_peer_credentials_are_unknown() {
    let no_pid = PeerCred {
        uid: 900,
        gid: 900,
        pid: 0,
    };
    assert_eq!(check_peer(no_pid, &[900]), Err(PeerDenial::Unknown));
}

#[test]
fn replayed_request_id_is_refused_within_the_window() {
    let mut ledger = ReplayLedger::new();
    assert!(ledger.accept("req-1"));
    assert!(!ledger.accept("req-1"), "second use is a replay");
    assert!(ledger.accept("req-2"));
}
