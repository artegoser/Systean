# Phase 21 — Compilation-context and source-ownership audit

This audit records which Systean subsystems are allowed to claim whole-package validity and which are intentionally fragment compilers. It exists to prevent a recurrence of the Phase 18 unit-bridge regression, where an auxiliary compilation path silently used a smaller semantic context than production.

## Whole-package paths

| Boundary | Context | Normative-source ownership | Required invariant |
| --- | --- | --- | --- |
| `LanguagePackage::load` / native compiler | whole package | `source_discovery::typed_semantic_files`, package manifest/corpora, recursive docs discovery | the canonical production path; all revision-required layers must validate |
| package provenance/fingerprint | whole package | `source_discovery::normative_files`, delegating the typed subtree to `typed_semantic_files` | every fingerprinted typed source is also compiled |
| author embedded-parity tests | whole package source inventory | public `compiler::discover_typed_source_paths` and `discover_documentation_source_paths` views over the same discovery helpers | parity tests cannot silently retain the old four-file inventory |
| WASM embedded package | whole package | build-time inventory generated with the same `source_discovery.rs` helpers | browser and native must embed/compile the same recursive typed/docs source sets |
| CLI | whole package | `LanguagePackage::load` | CLI never owns a second compiler/source inventory |
| workbench | already-validated package | caller-provided `LanguagePackage` | workbench projections do not construct a language package |
| site | whole browser package | WASM `LanguagePackage` | site-generated language data has no independent semantic source inventory |
| documentation compilation | whole public-word coverage + explicit documentation fixture | recursive `.sydoc` discovery; fixture directives live in `.sydoc` | examples cannot rely on hidden Rust vocabulary/context defaults |
| units/literals | whole structured-literal layer | typed unit IDs + `units.toml` metadata + literal config | aliases/symbols/forms are validated in the namespaces runtime actually uses |
| effects/surface projection | whole typed semantic package | compiled typed declarations only after semantic validation | ill-typed semantic definitions cannot reach later projections |

## Explicit fragment paths

The following APIs/tests intentionally compile fragments. They **must not** be described as whole-language validation:

- `spec::compile_typed_sources(...)` accepts exactly the supplied `.semsys` sources. The caller owns every dependency of that fragment explicitly.
- Phase 21 negative typed-definition/effect/surface tests deliberately construct minimal type universes in source strings.
- older syntax/discourse/proper-name tests that call `LanguagePackage::from_sources(...)` explicitly pass a deliberately selected modified typed fixture set. These are synthetic revision-0 fragment packages and do not establish released-package compatibility. Phase 19 package-extension tests and the versioned workbench parity test now use the shared recursive author inventory instead of a top-level scan/four-file list.
- legacy `spec::compile_path` / `load_specifications` compile the archived pre-Phase-18 semantic DSL. They are not a source of current typed-package validity.

A fragment failure caused by an omitted dependency is a fixture error. The fix is to supply that dependency, not to weaken production checking.

## Locked invariants

1. No production subsystem may maintain a hand-written list of `typed/*.semsys` files.
2. Recursive typed source discovery is path-sorted before compilation and provenance hashing.
3. Documentation example context is source data and therefore changes the documentation fingerprint when edited.
4. A revision-20+ versioned constructor cannot return a package without documentation sources.
5. WASM must pass documentation into the complete constructor; post-construction attachment is not a production path.
6. Semantic definition validation completes before surface and effect compilation begins.
7. Unit `id` and spoken aliases share the same case-folded lookup namespace used by `UnitRegistry::by_name`; written symbols remain a separate namespace.
8. English alignment offsets crossing the WASM boundary are explicitly UTF-16 code units, matching JavaScript string coordinates.

## Closed audit regression

- The Phase 18 unit-bridge regression compiled `units.semsys` without the `core.semsys` type universe and therefore failed on the seven `*Dimension` types. The fixture now supplies its declared dependency; production validation was not weakened.
- Native semantic compilation and provenance now share recursive typed discovery; WASM build-time embedding is generated from the same discovery source; whole-package parity tests consume the public author-tooling view of that inventory.

## Remaining intentional gaps

- Full validation typestate is not yet implemented: synthetic revision-0 package constructors still return `LanguagePackage` for legacy test ergonomics.
- Definitional reduction is not yet implemented; Phase 18 definitions are now type-checked but defined ordinary roots still remain opaque at runtime.
- Phase 22 will redesign occurrence/proposition and other language-model contracts; this audit does not freeze those semantics.
