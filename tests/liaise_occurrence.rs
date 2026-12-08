//! One code as it occurred: it keeps the code's stable identity, the time it was observed, the caller's own context and
//! the evidence its report carries; two contexts never change what the code means; it is counted the way a raised code
//! is counted; with `serde` it travels and comes back equal.

use liaise::{Liaise, LiaiseAccumulator, LiaiseCodes, LiaiseEvent, LiaiseOccurrence};

#[derive(Debug, Clone, LiaiseCodes)]
#[liaise(prefix = "PWD", domain = "tests.occurrence")]
enum Refusal {
    #[liaise(code = 8, msg = "`{owner}` is outside the hierarchy", category = "reach", evidence(owner))]
    OutsideHierarchy { owner: String },
    #[liaise(code = 3, msg = "the delegation would widen", severity = "warning")]
    WouldWiden,
}

/// The caller's context: Liaise has no type for any of it and never reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Rehearsal { epoch: u64, workspace: String, artifact: Option<String> }

fn context(epoch: u64) -> Rehearsal { Rehearsal { epoch, workspace: "ws-a".into(), artifact: Some("artifact-9".into()) } }

fn outside() -> Refusal { Refusal::OutsideHierarchy { owner: "agent-7".into() } }

#[test]
fn an_occurrence_keeps_the_codes_stable_identity() {
    let occurrence = LiaiseOccurrence::observed(&outside(), 1_000, context(4));
    assert_eq!(occurrence.code(), "PWD0008");
    assert_eq!(occurrence.descriptor, outside().descriptor());
    assert_eq!(occurrence.descriptor_digest(), outside().descriptor().digest());
}

#[test]
fn an_occurrence_keeps_the_time_it_was_observed() {
    assert_eq!(LiaiseOccurrence::observed(&outside(), 1_717_000_123_456, ()).observed_at_ms, 1_717_000_123_456);
}

#[test]
fn an_occurrence_keeps_the_callers_context_as_given() {
    let occurrence = LiaiseOccurrence::observed(&outside(), 1_000, context(4));
    assert_eq!(occurrence.context, Rehearsal { epoch: 4, workspace: "ws-a".into(), artifact: Some("artifact-9".into()) });
    let unit = LiaiseOccurrence::observed(&outside(), 1_000, ());
    assert_eq!((unit.descriptor, unit.report), (occurrence.descriptor, occurrence.report), "the context is all that differs");
}

#[test]
fn an_occurrence_keeps_the_evidence_its_code_reports() {
    let occurrence = LiaiseOccurrence::observed(&outside(), 1_000, context(4));
    assert_eq!(occurrence.report, outside().liaise_report());
    assert_eq!(occurrence.report.evidence_value("owner"), Some("agent-7"));
    assert_eq!((occurrence.report.render(), occurrence.urgent), ("[PWD0008] `agent-7` is outside the hierarchy".to_string(), true));
}

#[test]
fn two_contexts_never_change_the_descriptor_or_its_digest() {
    let a = LiaiseOccurrence::observed(&outside(), 1_000, context(4));
    let b = LiaiseOccurrence::observed(&outside(), 9_000, Rehearsal { epoch: 5, workspace: "ws-b".into(), artifact: None });
    assert_ne!(a, b);
    assert_eq!((&a.descriptor, a.descriptor_digest(), &a.report.digest), (&b.descriptor, b.descriptor_digest(), &b.report.digest));
    let material = outside().descriptor().stable_material();
    assert!(!material.contains("ws-a") && !material.contains("epoch") && !material.contains("artifact"));
    assert_eq!(material, "liaise.descriptor.v1\ncode.len=7\ncode=PWD0008\nprefix.len=3\nprefix=PWD\ncode_id.len=1\ncode_id=8\ndomain.len=16\ndomain=tests.occurrence\nslug.len=17\nslug=outside-hierarchy\ncategory.len=5\ncategory=reach\nseverity.len=5\nseverity=error\nstability.len=12\nstability=experimental\nmessage_template.len=34\nmessage_template=`agent-7` is outside the hierarchy\nhelp.len=0\nhelp=\n");
}

#[test]
fn an_occurrence_is_counted_as_its_raised_code_is() {
    let mut raised = LiaiseAccumulator::new("example:delegation", "node-a");
    let mut occurred = LiaiseAccumulator::new("example:delegation", "node-a");
    for (code, at, epoch) in [(outside(), 1_000, 4), (Refusal::WouldWiden, 1_500, 4), (Refusal::OutsideHierarchy { owner: "agent-8".into() }, 2_000, 5)] {
        assert_eq!(raised.raise(&code, at), occurred.raise_occurrence(&LiaiseOccurrence::observed(&code, at, context(epoch))));
    }
    assert_eq!(raised.counted(), occurred.counted(), "two epochs of one code from one daemon count together, as before");
    assert_eq!(occurred.counted()[0].count, 2);
    let mixed = { let mut both = LiaiseAccumulator::new("example:delegation", "node-a"); both.raise(&outside(), 1_000); both.raise_occurrence(&LiaiseOccurrence::observed(&outside(), 3_000, ())); both.take() };
    assert_eq!((mixed.len(), mixed[0].count, mixed[0].first_at_ms, mixed[0].last_at_ms), (1, 2, 1_000, 3_000));
    let one = LiaiseOccurrence::observed(&Refusal::WouldWiden, 7, context(4));
    assert_eq!(LiaiseEvent::occurred(&one, "example:relayer", "node-a"), LiaiseEvent::raised(&Refusal::WouldWiden, "example:relayer", "node-a", 7));
}

#[cfg(feature = "serde")]
#[test]
fn an_occurrence_travels_and_comes_back_equal_and_its_event_keeps_the_pinned_wire_form() {
    let occurrence = LiaiseOccurrence::observed(&outside(), 1_000, context(4));
    let json = serde_json::to_string(&occurrence).unwrap();
    let back: LiaiseOccurrence<Rehearsal> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, occurrence);
    assert_eq!(back.descriptor_digest(), outside().descriptor().digest());
    assert!(json.contains(r#""context":{"epoch":4,"workspace":"ws-a","artifact":"artifact-9"}"#) && json.contains(r#""observed_at_ms":1000"#));
    let event = LiaiseEvent::occurred(&occurrence, "example:delegation", "node-a");
    assert_eq!(serde_json::to_string(&event).unwrap(), r#"{"code":"PWD0008","severity":"error","urgent":true,"daemon":"example:delegation","node":"node-a","count":1,"first_at_ms":1000,"last_at_ms":1000}"#);
}
