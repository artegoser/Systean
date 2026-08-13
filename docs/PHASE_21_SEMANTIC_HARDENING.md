# Phase 21 — Semantic compiler and package hardening

Status: **in progress** — typed semantic, effect, surface, package-source, documentation, unit-namespace, and UTF-16 alignment hardening implemented; executable definitional reduction, validation typestate, structured alignment, and author-toolchain validation remain
Depends on: Phase 20
Blocks: Phase 22 language-model redesign and all later pre-1.0 work

## Goal

Make the guarantees claimed by the Phase 18–20 architecture true at every production boundary before changing the language model again.

This phase is deliberately **not** a language-feature phase. It closes compiler, validation, package-construction, documentation, provenance, and API holes that can currently make an invalid or incomplete language package appear valid.

The governing rule is:

> If a public API returns a validated `LanguagePackage`, every invariant required by the package revision must have been checked by the same compiler pipeline used by the canonical native package.

A test fixture, WASM constructor, documentation compiler, or auxiliary compiler must never silently operate in a smaller semantic/source context than production unless that reduced context is represented by a distinct explicitly-unvalidated type.

---

## 1. Real typed definition checking

Phase 18 definitions currently resolve names, arity, and dependency cycles, but do not fully prove expression types.

Implement a real typed elaboration pass for every definition body.

- [x] Infer/check the type of every parameter reference.
- [x] Check every constructor/function application argument against the callee's declared parameter type.
- [x] Check higher-order argument signatures, including lambda/binder parameter and return types.
- [x] Check generic/subtype compatibility through the compiled subtype graph rather than source-name shortcuts.
- [x] Check intrinsic-backed calls against their declared semantic signature.
- [x] Check that the final definition-body type is compatible with the symbol's declared result type.
- [x] Add explicit compiler diagnostics for type mismatch, invalid higher-order application, invalid subtype substitution, and invalid result type.
- [x] Ensure diagnostics contain symbol/source provenance and the failing expression path.
- [x] Reject invalid definitions during whole-package compilation, before surface/discourse projection.

Required adversarial examples include definitions equivalent to:

```text
word broken($e: Entity) -> Proposition = logic.not($e)
```

and definitions whose nested call is incorrectly typed even though outer arity is valid.

Implementation note (Phase 21): definition bodies are now recursively typed before any surface or effect projection. Dedicated diagnostics cover nested mismatch, invalid higher-order application, incompatible generic/subtype substitution, invalid declared result types, constructor-field mismatch, and untyped literals. The remaining semantic gap is definitional reduction: validated definitions still do not yet determine canonical runtime identity.

---

## 2. Executable definitional semantics

A `definition` must not merely affect the semantic fingerprint while runtime surface lowering continues to emit the defined symbol unchanged.

Choose and implement one explicit canonical contract:

- [ ] Defined symbols elaborate/evaluate into their formal definition for canonical semantic identity; or
- [ ] defined symbols remain opaque canonical symbols **only if** the architecture/specification is rewritten to say that definitions are non-reducing axiomatic metadata.

The intended Phase 18 architecture is the first option, so implementation should default to definitional reduction unless a design review explicitly changes it.

For definitional reduction:

- [ ] Compile definition bodies into ID-based typed executable IR.
- [ ] Substitute arguments structurally, never by source-name/string rewriting.
- [ ] Normalize definitions deterministically.
- [ ] Define and test alpha-equivalence for local binders.
- [ ] Preserve termination via compile-time cycle rejection and bounded/structurally terminating normalization rules.
- [ ] Ensure changing a definition body changes actual canonical semantics, not only the fingerprint.
- [ ] Remove root-specific evaluation branches that exist only because the generic definition engine is missing.
- [ ] Keep `meta.resolve`, `meta.hole`, context lookup, and intrinsic-backed behavior explicit as typed semantic operations rather than hidden root-name special cases.
- [ ] Add golden tests proving that a surface expression using a defined root lowers to the expected reduced canonical term.
- [ ] Add mutation tests proving that changing a definition body changes runtime canonical output.

---

## 3. Typed Phase 19 effect programs

Effect programs must be semantically type-checked, not merely structurally parsed.

- [x] Give every effect opcode/act a typed signature.
- [x] Type-check `assertion`, `question`, `command`, and `request` content as `Proposition` where required.
- [x] Type-check `expressive` content as the intended subjective/experience type.
- [x] Type-check focus/topic targets against structurally present compatible values.
- [x] Type-check repair targets and replacement content.
- [x] Type-check `choice`/coordination operators as compatible proposition combinators.
- [x] Check effect-program parameter references against the owning surface/semantic declaration.
- [x] Reject effect programs whose argument arity is correct but whose types are wrong.
- [x] Produce compile-time diagnostics with the exact effect instruction and expected/actual types.
- [x] Add negative tests for every effect opcode family.

Runtime pragmatics should no longer be the first point at which an invalid effect program can fail.

---

## 4. Typed surface DSL validation

Surface declarations must prove their semantic contract at package-compile time.

- [x] Type-check every captured value against the semantic slot it fills.
- [x] Require bare/opaque text capture to produce the declared `Text`-compatible type.
- [x] Type-check binder restriction/body signatures.
- [x] Type-check `outer` constructions and require their declared result/category to match the structural contract.
- [x] Check infix/prefix/postfix placement metadata against arity and role ownership.
- [x] Check canonical generation frames against the same typed argument model used by parsing.
- [x] Ensure reversible lexical forms cannot compile when parse and generation types differ.
- [x] Ensure surface constructors cannot smuggle a value of the wrong semantic type merely because the positional frame is valid.
- [x] Add adversarial package tests for capture, binder, outer, and reversible-rule mismatches.

---

## 5. One complete package-construction path

The public API must not be able to manufacture a current-revision `LanguagePackage` that skipped revision-required compilation stages.

- [ ] Define one canonical complete package constructor/load path.
- [x] Make Phase 20+ documentation mandatory for a Phase 20+ validated package revision.
- [x] Make effects/surface/typed semantics mandatory according to revision gates.
- [x] Prevent `from_versioned_sources_full()` or equivalent helpers from returning a fully validated current-revision package while documentation is absent.
- [x] Make WASM/native/CLI call the same complete constructor rather than manually attaching omitted layers afterward.
- [ ] Represent synthetic/minimal/test packages with an explicit distinct validation state/type.
- [ ] Restrict revision-0/test-only constructors to tests/internal code where practical.
- [x] Ensure a package's validation report records every required layer that was compiled.
- [x] Add tests that intentionally omit one required current-revision source family and require construction to fail.

---

## 6. Unified recursive normative-source discovery

Every component that fingerprints, compiles, reports provenance for, or watches normative sources must use exactly the same source-discovery result.

- [x] Introduce one recursive typed-source discovery function.
- [x] Use it for semantic compilation.
- [x] Use it for package provenance/fingerprinting.
- [x] Use it for compatibility snapshots.
- [x] Use it for diagnostics/file ownership.
- [x] Sort canonical paths deterministically before compilation/fingerprinting.
- [x] Reject duplicate logical module identities regardless of directory nesting.
- [x] Add a regression fixture with `language/typed/subdir/example.semsys` and prove it is both compiled and fingerprinted.
- [x] Remove independent directory scans that can disagree about the normative source set.

---

## 7. Documentation compiler without hidden Systean vocabulary fixtures

The generic documentation compiler must not know concrete language roots such as `sol`, `mov`, or `viv`, and canonical examples must not depend on secret aliases unavailable to a learner.

- [x] Remove root-specific example setup from generic Rust documentation code.
- [x] Distinguish explicit context fixtures from ordinary lexical examples.
- [x] Keep legitimate context-dependent examples (`mi`, `tu`, `nau`, typed `ref`, etc.) explicit and declarative.
- [x] Replace hidden `prop` / `prun` / `habit` aliases with real Systean expressions once Phase 22 occurrence design is complete, or declare any required example context directly in `.sydoc`.
- [x] Make example fixture/context part of documentation source/provenance when it materially affects executability.
- [x] Require every canonical example to contain or structurally exercise the documented root/construction.
- [x] Reject documentation entries whose examples all test unrelated vocabulary.
- [x] Continue pinning expected canonical semantics so grammar/semantic drift cannot silently rewrite examples.
- [x] Ensure documentation compiler code is language-generic: no checks keyed by literal Systean root strings.

---

## 8. English alignment encoding

Rust byte offsets are not a safe browser string-index contract.

- [x] Replace ambiguous raw byte-offset alignment at the WASM boundary.
- [ ] Prefer structured rendered segments with semantic-path provenance.
- [x] If offsets remain necessary, define the encoding explicitly and expose browser-safe UTF-16 offsets for JavaScript consumers.
- [ ] Support many-to-one, one-to-many, and discontinuous mappings.
- [x] Test opaque text containing Cyrillic, emoji, combining marks, and astral Unicode characters.
- [ ] Ensure native and WASM alignment identify the same logical rendered segments.
- [ ] Make Phase 23 analyzer consume only the corrected alignment contract.

---

## 9. Unit namespace collision hardening

Unit IDs and spoken aliases currently enter a shared runtime lookup namespace and must be validated as one namespace.

- [x] Reject cross-collisions between one unit's `id` and another unit's `spoken` alias.
- [x] Reject case-folded collisions using exactly the same normalization as runtime lookup.
- [x] Check symbol collisions separately according to the actual written-unit grammar.
- [x] Reject aliases that collide with reserved structural/literal forms where relevant.
- [x] Add property/adversarial tests proving lookup insertion order cannot change resolution.

---

## 10. Validation-state API separation

A single Rust type should not imply guarantees that some constructors skipped.

- [ ] Introduce an explicit distinction between parsed/source package, partially compiled package, and fully validated language package, or an equivalent typestate design.
- [ ] Make production parser/generator/discourse APIs accept only the fully validated form.
- [ ] Keep test helpers ergonomic without weakening production guarantees.
- [ ] Ensure serialization/reporting exposes package revision plus validation state where needed.
- [ ] Prevent a synthetic revision-0 package from accidentally entering production compatibility logic as if it were a released language revision.

---

## 11. Cross-layer release-gate audit

Systematically search for the same class of bug as the Phase 18 isolated-unit test failure: one subsystem compiling a narrower context than production.

Audit and unify context/source ownership for:

- [x] typed semantics;
- [x] units;
- [x] literals;
- [x] surface declarations;
- [x] effect programs;
- [x] documentation;
- [x] compatibility snapshots;
- [x] CLI helpers;
- [x] WASM constructors;
- [x] workbench projections;
- [x] site-generated data;
- [x] test fixtures.

For every auxiliary compiler/test fixture, document whether it intentionally compiles a fragment or the whole package. Fragment compilers must require their dependencies explicitly and must never claim whole-package validity.

---

## 12. Status/provenance cleanup

- [ ] Update Phase 18–20 validation status after the successful author-toolchain run.
- [x] Record the fixed Phase 18 unit-bridge fixture regression as a closed audit item.
- [x] Ensure roadmap completion claims distinguish implemented code, validated package behavior, and remaining redesign work.
- [x] Remove statements implying Phase 18/19 semantic architecture is final before this hardening phase passes.

---

## Required validation

Phase 21 is complete only when all of the following pass:

- [ ] `cargo test --workspace`
- [ ] `cargo run --bin systean -- check`
- [ ] `cd site && pnpm check`
- [ ] `cd site && pnpm build`
- [ ] negative typed-definition corpus
- [ ] negative typed-effect corpus
- [ ] negative typed-surface corpus
- [ ] nested-source discovery regression suite
- [ ] package-completeness constructor tests
- [ ] documentation no-hidden-fixture tests
- [ ] Unicode native/WASM alignment parity tests
- [ ] unit namespace collision tests
- [ ] mutation test proving definition-body changes alter canonical runtime semantics

Completion result: the compiler/package API actually enforces the semantic, surface, effect, documentation, and provenance guarantees claimed by the architecture, and no current-revision language package can bypass them through an alternate construction path.
