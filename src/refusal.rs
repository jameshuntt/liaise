//! Refusals: liaise-coded findings, each at the origin of the fact it is about.
//!
//! A [`Refusal`] is a [`LiaiseReport`] (what was refused, with its code) and the origin it is about, or none for the
//! input as a whole. [`Refusals`] keeps every one a check gave, in the order given, whatever code type each came
//! from, and lets them be read ([`Refusals::iter`], [`Refusals::codes`]). The origin is the caller's type: a proc
//! macro's span, a document's byte range, a statement index; [`Refusals::map_origin`] moves a list from one to
//! another. How the frontend shows them is its own business ([`Refusals::render_with`]). [`DiagBuffer`](crate::DiagBuffer)
//! stays the located buffer of one code type; this is the list whose entries mix code types and can be read.

use alloc::{string::String, vec, vec::Vec};
use core::{fmt, marker::PhantomData};

use crate::{Combine, Liaise, LiaiseReport};

/// One refusal: the coded report, and the origin it is about (`None`: the input as a whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal<O> {
    pub report: LiaiseReport,
    pub at: Option<O>,
}

/// How [`Refusals`]' `Display` shows a located refusal's origin, written right after its `[CODE] message` (with its
/// own separator). The origin type is often another crate's, so the shower is a type of the caller's own.
pub trait ShowOrigin<O> {
    fn show(at: &O, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

/// Shows no origin: `Display` is the rendered reports, one per line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unshown;

impl<O> ShowOrigin<O> for Unshown {
    fn show(_: &O, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }
}

/// Every refusal a check gave, in the order given, each at origin type `O`; `S` shows the origins in `Display`.
pub struct Refusals<O, S = Unshown> {
    items: Vec<Refusal<O>>,
    show: PhantomData<fn() -> S>,
}

impl<O, S> Refusals<O, S> {
    pub fn new() -> Self { Self { items: Vec::new(), show: PhantomData } }

    /// A list holding one refusal of `code` at `at`.
    pub fn one(at: O, code: impl Liaise) -> Self {
        let mut refusals = Self::new();
        refusals.refuse(at, code);
        refusals
    }

    /// Refuse `code` at `at`.
    pub fn refuse(&mut self, at: O, code: impl Liaise) { self.items.push(Refusal { report: code.liaise_report(), at: Some(at) }); }

    /// Refuse `code` about the input as a whole.
    pub fn refuse_unlocated(&mut self, code: impl Liaise) { self.items.push(Refusal { report: code.liaise_report(), at: None }); }

    /// Keep the value of `result`, or keep its refusals and return `None`.
    pub fn absorb<T>(&mut self, result: Result<T, Self>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(refusals) => { self.items.extend(refusals.items); None }
        }
    }

    /// `value` when nothing was refused, else every refusal.
    pub fn finish<T>(self, value: T) -> Result<T, Self> { if self.items.is_empty() { Ok(value) } else { Err(self) } }

    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn iter(&self) -> impl Iterator<Item = &Refusal<O>> { self.items.iter() }

    /// The codes refused, in order (`CGN0002`, ...).
    pub fn codes(&self) -> Vec<&str> { self.items.iter().map(|refusal| refusal.report.code.as_str()).collect() }

    /// Every refusal turned into the frontend's error by `convert(rendered, at)`, folded with [`Combine`] (a
    /// `syn::Error` in a proc macro, a `String` in a tool). `None` when nothing was refused. `rendered` is
    /// `[CODE] message`.
    pub fn render_with<E: Combine>(self, mut convert: impl FnMut(String, Option<O>) -> E) -> Option<E> {
        let mut out: Option<E> = None;
        for refusal in self.items {
            let error = convert(refusal.report.render(), refusal.at);
            match out.as_mut() { Some(first) => first.combine(error), None => out = Some(error) }
        }
        out
    }

    /// The same refusals, in the same order, each origin mapped by `map` (shown with [`Unshown`]).
    pub fn map_origin<P>(self, mut map: impl FnMut(O) -> P) -> Refusals<P> {
        Refusals { items: self.items.into_iter().map(|refusal| Refusal { report: refusal.report, at: refusal.at.map(&mut map) }).collect(), show: PhantomData }
    }
}

impl<O, S> Default for Refusals<O, S> {
    fn default() -> Self { Self::new() }
}

impl<O: Clone, S> Clone for Refusals<O, S> {
    fn clone(&self) -> Self { Self { items: self.items.clone(), show: PhantomData } }
}

impl<O: fmt::Debug, S> fmt::Debug for Refusals<O, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct("Refusals").field("items", &self.items).finish() }
}

impl<O, S> From<Refusal<O>> for Refusals<O, S> {
    fn from(refusal: Refusal<O>) -> Self { Self { items: vec![refusal], show: PhantomData } }
}

/// Each refusal as `[CODE] message` and its origin as `S` shows it, one per line.
impl<O, S: ShowOrigin<O>> fmt::Display for Refusals<O, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, refusal) in self.items.iter().enumerate() {
            if index > 0 { f.write_str("\n")?; }
            f.write_str(&refusal.report.render())?;
            if let Some(at) = &refusal.at { S::show(at, f)?; }
        }
        Ok(())
    }
}

impl<O: fmt::Debug, S: ShowOrigin<O>> core::error::Error for Refusals<O, S> {}
