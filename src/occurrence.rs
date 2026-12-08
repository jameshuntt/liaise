//! One Liaise code as it actually occurred: WHAT kind of error (its descriptor, whose digest is its stable identity),
//! THIS instance (its report: message, tokens, evidence), WHEN it was observed, and the caller's own context — where,
//! in which run, under which epoch or scope. Liaise never reads the context, so the meaning of a code and its digest
//! never depend on it.
//!
//! It is the source the counted and stored forms are projected from: [`LiaiseEvent::occurred`](crate::LiaiseEvent::occurred)
//! and [`LiaiseAccumulator::raise_occurrence`](crate::LiaiseAccumulator::raise_occurrence) count it the way a raised code
//! is counted, per code, daemon and node. Counting per context (per epoch, say) is a projection over the contexts the
//! caller keeps; the event and its grouping stay as they are.

use crate::{Liaise, LiaiseDescriptor, LiaiseDigest, LiaiseReport};

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiaiseOccurrence<C> {
    /// What kind of error: `Liaise::descriptor()`. Its `digest()` is the code's stable identity.
    pub descriptor: LiaiseDescriptor,
    /// This instance as rendered: `Liaise::liaise_report()`, with its message, tokens, evidence and own digest.
    pub report: LiaiseReport,
    /// `Liaise::is_urgent` when it occurred: what its event carries as `urgent`.
    pub urgent: bool,
    /// When it was observed, in milliseconds since the epoch (the clock of `LiaiseEvent`'s first and last times).
    pub observed_at_ms: u64,
    /// The caller's own: where, in which run, under which epoch or scope.
    pub context: C,
}

impl<C> LiaiseOccurrence<C> {
    /// `diagnostic` observed at `observed_at_ms`, in `context`.
    pub fn observed(diagnostic: &impl Liaise, observed_at_ms: u64, context: C) -> Self {
        Self { descriptor: diagnostic.descriptor(), report: diagnostic.liaise_report(), urgent: diagnostic.is_urgent(), observed_at_ms, context }
    }

    /// The code: its prefix and four-digit id (`PWD0008`).
    pub fn code(&self) -> &str { &self.descriptor.code }

    /// The code's stable identity, `LiaiseDescriptor::digest`: the same whatever the time and context.
    pub fn descriptor_digest(&self) -> LiaiseDigest { self.descriptor.digest() }
}
