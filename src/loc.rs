use alloc::string::String;

pub trait DiagnosticLoc: Clone {
    fn source_display(&self) -> String;
}

#[derive(Debug, Clone)]
pub struct LineLoc {
    pub file: &'static str,
    pub line: u32,
}

impl DiagnosticLoc for LineLoc {
    fn source_display(&self) -> String { alloc::format!("{}:{}", self.file, self.line) }
}

/// One fact and where it was stated: the `value`, and `at`, an origin of the caller's own type (a span, a file and
/// line, a statement index). Liaise never reads the origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located<T, O> {
    pub value: T,
    pub at: O,
}

impl<T, O> Located<T, O> {
    pub fn new(value: T, at: O) -> Self { Self { value, at } }
    /// The same fact with its origin mapped (a span to a line, a statement to its index).
    pub fn map_origin<P>(self, map: impl FnOnce(O) -> P) -> Located<T, P> { Located { value: self.value, at: map(self.at) } }
}
