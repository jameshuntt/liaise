# Changelog

## 0.2.5 (2026-12-07)

Additions only; every 0.2.4 item, its behavior, the descriptor and report digests and `LiaiseEvent`'s wire form are
unchanged.

- `Located<T, O>` (`loc`): a fact and where it was stated, at an origin of the caller's type; `new`, `map_origin`.
- `Refusal<O>`, `Refusals<O, S = Unshown>`, `ShowOrigin<O>`, `Unshown` (`refusal`): every refusal a check gave, each a
  `LiaiseReport` at an `Option<O>`, of any code type, in order and readable: `new`, `one`, `refuse`,
  `refuse_unlocated`, `absorb`, `finish`, `iter`, `codes`, `len`, `is_empty`, `render_with`, `map_origin`; `Display`
  (origins shown by `S`), `Error`, `From<Refusal<O>>`. The form codegen-1o kept locally until liaise had it.
- `LiaiseOccurrence<C>` (`occurrence`): one code as it occurred — descriptor, report, urgent, `observed_at_ms` and a
  caller-owned `context`; `observed`, `code`, `descriptor_digest`. `LiaiseEvent::occurred` and
  `LiaiseAccumulator::raise_occurrence` count it as `raise` counts its code.
- `LiaiseRegistry::stable_material` and `digest`: sha256 over `liaise.registry.v1|<id>` and each descriptor digest in
  order — the registry digest sidecar_evidence pins (its four catalog generations reproduce).
- Under `serde`: `LiaiseDescriptor`, `LiaiseReport` (fields and digest; refused when its fields do not give its
  digest), `LiaiseToken`, `LiaiseEvidence`, `LiaiseStability`, `LiaiseOccurrence`.

Proof: `tests/liaise_refusals.rs`, `tests/liaise_registry_digest.rs`, `tests/liaise_report_serde.rs`,
`tests/liaise_occurrence.rs`; `tests/liaise_event.rs` (the event's wire form, unchanged).
