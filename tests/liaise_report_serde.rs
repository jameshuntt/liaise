//! With `serde`: a code's descriptor and report travel and come back equal; the report's digest is rebuilt from its
//! fields and a report whose fields no longer give it is refused; the event's wire form is the one already pinned.
#![cfg(feature = "serde")]

use liaise::{Liaise, LiaiseCodes, LiaiseDescriptor, LiaiseReport, LiaiseStability};

#[derive(Debug, Clone, LiaiseCodes)]
#[liaise(prefix = "PWX", domain = "tests.serde")]
enum Code {
    #[liaise(code = 8, msg = "`{owner}` is outside the hierarchy", severity = "warning", stability = "stable", category = "reach", help = "grant a Reach edge", token(owner = owner), evidence(owner))]
    Outside { owner: String },
}

#[test]
fn a_descriptor_and_a_report_come_back_equal_and_keep_their_digests() {
    let code = Code::Outside { owner: "agent-7".into() };
    let descriptor = code.descriptor();
    let back: LiaiseDescriptor = serde_json::from_str(&serde_json::to_string(&descriptor).unwrap()).unwrap();
    assert_eq!((&back, back.digest()), (&descriptor, descriptor.digest()));
    let report = code.liaise_report();
    let json = serde_json::to_string(&report).unwrap();
    let back: LiaiseReport = serde_json::from_str(&json).unwrap();
    assert_eq!(back, report);
    assert_eq!((back.evidence_value("owner"), back.token_value("owner")), (Some("agent-7"), Some("agent-7")));
    assert_eq!(serde_json::to_string(&LiaiseStability::Stable).unwrap(), r#""stable""#);
}

#[test]
fn the_reports_wire_form_is_its_fields_and_its_digest_never_its_material() {
    let report = Code::Outside { owner: "agent-7".into() }.liaise_report();
    let json = serde_json::to_string(&report).unwrap();
    assert_eq!(json, format!(r#"{{"code":"PWX0008","prefix":"PWX","code_id":8,"domain":"tests.serde","slug":"outside","category":"reach","severity":"warning","stability":"stable","message":"`agent-7` is outside the hierarchy","help":"grant a Reach edge","tokens":[{{"kind":"owner","key":"owner","value":"agent-7"}}],"evidence":[{{"key":"owner","value":"agent-7"}}],"digest":"{}"}}"#, report.digest));
    assert!(!json.contains("liaise.report.v1"));
}

#[test]
fn a_report_whose_fields_do_not_give_its_digest_is_refused() {
    let report = Code::Outside { owner: "agent-7".into() }.liaise_report();
    let altered = serde_json::to_string(&report).unwrap().replace("agent-7", "agent-8");
    let refused = serde_json::from_str::<LiaiseReport>(&altered).unwrap_err();
    assert!(refused.to_string().contains("do not give its digest"), "{refused}");
}
