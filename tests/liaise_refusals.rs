//! Located facts and the refusal list: codes of several types in one list, each at its origin, read back in order,
//! absorbed and finished, rendered by the frontend, mapped to another origin, shown with or without the origin.

use core::fmt;
use liaise::{LiaiseCodes, Located, Refusal, Refusals, ShowOrigin, Unshown};

#[derive(Debug, Clone, LiaiseCodes)]
#[liaise(prefix = "RDR")]
enum Reading {
    #[liaise(code = 1, msg = "`{key}` is missing")]
    Missing { key: String },
    #[liaise(code = 2, msg = "the document is unreadable")]
    Unreadable,
}

#[derive(Debug, Clone, LiaiseCodes)]
#[liaise(prefix = "OWN")]
enum Own {
    #[liaise(code = 7, msg = "`{name}` is used twice")]
    Twice { name: String },
}

/// A byte range, the origin a document reader carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bytes { start: usize, end: usize }

/// Shows a byte range the way a tool reading one document does.
#[derive(Debug, Clone, Copy, Default)]
struct ShowBytes;
impl ShowOrigin<Bytes> for ShowBytes {
    fn show(at: &Bytes, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, " (bytes {}..{})", at.start, at.end) }
}

type Doc = Refusals<Bytes, ShowBytes>;

#[test]
fn a_located_fact_keeps_its_value_and_origin_and_maps_the_origin() {
    let name = Located::new("red".to_string(), Bytes { start: 4, end: 9 });
    assert_eq!((name.value.as_str(), name.at), ("red", Bytes { start: 4, end: 9 }));
    let line = name.clone().map_origin(|at| at.start / 4);
    assert_eq!(line, Located { value: "red".to_string(), at: 1 });
}

#[test]
fn codes_of_two_types_are_kept_in_order_each_at_its_origin() {
    let mut refusals = Doc::new();
    assert!(refusals.is_empty());
    refusals.refuse(Bytes { start: 0, end: 3 }, Reading::Missing { key: "name".into() });
    refusals.refuse_unlocated(Reading::Unreadable);
    refusals.refuse(Bytes { start: 5, end: 8 }, Own::Twice { name: "red".into() });
    assert_eq!((refusals.len(), refusals.codes()), (3, vec!["RDR0001", "RDR0002", "OWN0007"]));
    let at: Vec<_> = refusals.iter().map(|refusal| refusal.at).collect();
    assert_eq!(at, [Some(Bytes { start: 0, end: 3 }), None, Some(Bytes { start: 5, end: 8 })]);
    assert_eq!(refusals.iter().next().unwrap().report.message, "`name` is missing");
}

#[test]
fn absorb_keeps_a_value_or_the_refusals_and_finish_gives_one_or_the_other() {
    let mut refusals = Doc::default();
    assert_eq!(refusals.absorb(Ok::<_, Doc>(5)), Some(5));
    assert_eq!(refusals.absorb(Err::<u8, _>(Doc::one(Bytes { start: 1, end: 2 }, Reading::Unreadable))), None);
    assert_eq!(refusals.codes(), ["RDR0002"]);
    assert_eq!(refusals.finish("spec").unwrap_err().len(), 1);
    assert_eq!(Doc::new().finish("spec").unwrap(), "spec");
    let one: Doc = Refusal { report: liaise::Liaise::liaise_report(&Reading::Unreadable), at: None }.into();
    assert_eq!(one.codes(), ["RDR0002"]);
}

#[test]
fn render_with_folds_every_refusal_into_the_frontends_error() {
    let mut refusals = Doc::new();
    refusals.refuse(Bytes { start: 2, end: 4 }, Reading::Missing { key: "hex".into() });
    refusals.refuse_unlocated(Reading::Unreadable);
    let rendered = refusals.render_with(|message, at| match at { Some(at) => format!("doc.1o@{}: {message}", at.start), None => format!("doc.1o: {message}") });
    assert_eq!(rendered.unwrap(), "doc.1o@2: [RDR0001] `hex` is missing\ndoc.1o: [RDR0002] the document is unreadable");
    assert!(Doc::new().render_with(|message, _| message).is_none(), "nothing refused: no error");
}

#[test]
fn display_shows_the_origin_only_when_asked_and_the_list_is_an_error() {
    let mut refusals = Doc::new();
    refusals.refuse(Bytes { start: 3, end: 7 }, Own::Twice { name: "red".into() });
    refusals.refuse_unlocated(Reading::Unreadable);
    assert_eq!(refusals.to_string(), "[OWN0007] `red` is used twice (bytes 3..7)\n[RDR0002] the document is unreadable");
    let plain: Refusals<Bytes> = refusals.clone().map_origin(|at| at);
    assert_eq!(plain.to_string(), "[OWN0007] `red` is used twice\n[RDR0002] the document is unreadable");
    let boxed: Box<dyn std::error::Error> = Box::new(refusals.clone());
    assert_eq!(boxed.to_string(), refusals.to_string());
    assert!(format!("{refusals:?}").starts_with("Refusals { items: [Refusal { report: LiaiseReport {"));
    let _: Refusals<u32, Unshown> = Refusals::new();
}

#[test]
fn map_origin_keeps_every_refusal_and_its_order() {
    let mut refusals = Doc::new();
    refusals.refuse(Bytes { start: 0, end: 1 }, Reading::Unreadable);
    refusals.refuse_unlocated(Own::Twice { name: "a".into() });
    refusals.refuse(Bytes { start: 9, end: 12 }, Reading::Missing { key: "b".into() });
    let lines = refusals.map_origin(|at| at.start + 1);
    assert_eq!(lines.codes(), ["RDR0002", "OWN0007", "RDR0001"]);
    assert_eq!(lines.iter().map(|refusal| refusal.at).collect::<Vec<_>>(), [Some(1), None, Some(10)]);
}
