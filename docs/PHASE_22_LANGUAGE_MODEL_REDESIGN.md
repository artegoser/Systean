# Phase 22 — Pre-1.0 language-model redesign

Status: **planned**
Depends on: Phase 21
Blocks: Phase 23 learning site and Phase 24 Systean 1.0 freeze

## Goal

Correct the semantic design itself before it becomes a compatibility burden.

Phase 22 is a deliberate pre-1.0 breaking revision. Earlier author-selected/frozen forms are **not** considered 1.0-stable when they conflict with the redesign below. Compatibility with pre-1.0 corpora is useful for migration diagnostics, but preserving a flawed ontology is not a goal.

The redesign must keep the central Systean principles:

- deterministic parsing and generation;
- typed compositional semantics;
- explicit scope;
- no world-knowledge guessing;
- explicit unknown/unspecified/withheld information;
- deterministic reference failure instead of salience guessing;
- one normative source of truth;
- surface convenience may use typed context, but canonical semantics must expose what context was used.

---

## 1. Occurrence / proposition split

The current model makes ordinary predicates directly return `Proposition` while aspect operators require `Occurrence`, forcing host-level `process_of(...)`/`event_of(...)` reification.

Replace this with a coherent event/state/process model.

### Target invariants

- [ ] Eventive lexical semantics produces an explicit typed occurrence/event/process/state structure before assertion.
- [ ] Assertion/truth commitment is a separate semantic layer from the occurrence itself.
- [ ] Surface clauses may remain concise by inserting an explicit, deterministic assertion/holding construction during elaboration.
- [ ] Aspect operators consume the actual occurrence/process/state value directly.
- [ ] Temporal operators consume/modify the same occurrence model rather than wrapping opaque propositions.
- [ ] Repetition, habituality, duration, start, finish, cease, and interruption compose over one consistent occurrence ontology.
- [ ] Subjective states/events use the same occurrence/state architecture rather than a parallel exception.
- [ ] No ordinary example requires host-injected `process_of`, `event_of`, `state_of`, or `activity_of` values.

Possible conceptual shape, subject to implementation design:

```text
mov(mi) : Process
holds(mov(mi)) : Proposition
stop(mov(mi)) : Event/Proposition according to the final aspect ontology
```

The exact constructors are not frozen by this plan; the separation is.

---

## 2. Explicit temporal anchoring

Define exactly what an unmodified clause says about time.

- [ ] Specify event time, reference time, and speech/context time where semantically required.
- [ ] Define whether a bare asserted occurrence is anchored to `now`, existentially quantified over an interval, or uses another explicit default.
- [ ] If a surface default uses `now`, make that context dependency visible in canonical semantics.
- [ ] Define typed semantics for `ante`, `aft`, `pot`, date/time literals, timezone, interval, and duration against the occurrence model.
- [ ] Define aspect boundary semantics with explicit temporal relation rather than vague wrappers.
- [ ] Distinguish state holding, process ongoing, event occurrence, habitual recurrence, and generic timeless claims.
- [ ] Add contrast corpus for current, past/future relation, simultaneous/during, bounded/unbounded, repeated, habitual, started, finished, and ceased occurrences.

---

## 3. Strengthen semantic sorts without encoding world knowledge

Replace overloaded `Entity` slots that actually represent formal semantic roles.

Introduce typed categories/parameterized sorts where useful, for example:

```text
Dimension<T>
Criterion<T>
Measure<T, R>
Standard<D>
Intensity
Probability
Frequency
Domain<T>
```

- [ ] `sim` dimension must be a dimension, not an arbitrary entity.
- [ ] evaluative criteria/standards must have explicit typed roles.
- [ ] comparison/reference standards must be distinguishable from compared entities.
- [ ] statistical/typical measures must be functions/measures rather than opaque `Entity` placeholders.
- [ ] probabilities are constrained to their valid domain.
- [ ] intensities are constrained to their valid domain/scale.
- [ ] frequency values have an explicit semantic type.
- [ ] Keep ontological facts such as Person/Animal/Object as predicates unless a hard semantic sort is genuinely required; the compiler should reject category errors, not merely false or strange statements.

---

## 4. Remove `SubjectiveExperience <: Proposition`

Do not use subtype inheritance to make a state/event double as an asserted proposition.

- [ ] Model subjective state/affect/experience as occurrence/state-like semantic values.
- [ ] Assert/hold them through the same proposition-building mechanism as other states.
- [ ] Preserve the distinction between experienced affect, expressive affect, bodily subjective state, romantic/sexual/motivational state, and propositional attitude.
- [ ] Preserve current useful contrast tests while migrating their canonical IR.
- [ ] Ensure `emo` remains an explicit discourse/expressive layer rather than silently retyping content.

---

## 5. Separate query variables from unknown information

`unk` must not change meaning merely because it appears under a question operator.

- [ ] Keep `unk` exclusively as an information-status value: unknown to a specified/contextual knower.
- [ ] Introduce a distinct typed interrogative/query variable or value-question construction.
- [ ] Define truth questions separately from value/slot questions.
- [ ] Allow typed value questions over entities, numbers, occurrences, temporal values, text, propositions, and other supported domains.
- [ ] Make answer compatibility/type checking explicit.
- [ ] Remove analyzer/pragmatics logic that scans for `unk` to infer value-question intent.
- [ ] Add adversarial contrasts: unknown assertion vs question asking for a value vs deliberately unspecified vs withheld.

---

## 6. Redesign typical/statistical/probability/frequency semantics

Current generic/statistical constructions contain overly opaque `Entity` measure/domain slots.

- [ ] Represent the population/domain explicitly and typed.
- [ ] Represent the property/measure being generalized explicitly.
- [ ] Represent threshold/value/probability/frequency with typed numeric domains.
- [ ] Keep universal, existential, typical, majority, statistical, probability, and frequency claims formally distinct.
- [ ] Define exception tolerance/threshold behavior rather than relying on English glosses.
- [ ] Preserve scope over quantified variables structurally.
- [ ] Ensure controlled English can render every distinction without guessing the missing measure/property.

---

## 7. Real collection types and canonical set semantics

Replace binary `Entity`-returning collection constructors with typed collection values.

- [ ] Introduce/use `Set<T>` for unordered mathematical/set-like collections.
- [ ] Use `Sequence<T>` for ordered lists.
- [ ] Introduce a distinct `Group<T>` or justified collective-entity representation.
- [ ] Define homogeneity/union rules where mixed types are intended.
- [ ] Canonicalize set identity so member order does not change canonical semantics.
- [ ] Define duplicate-member behavior for sets.
- [ ] Preserve sequence order and duplicates for lists.
- [ ] Ensure generation has one canonical surface form for semantically identical sets.
- [ ] Add property tests for permutation invariance of sets and order sensitivity of sequences.

---

## 8. Targeted collective/distributive semantics

A wrapper around an entire proposition is insufficient when multiple plural/group arguments exist.

- [ ] Collective/distributive operators identify the exact group/binder/argument they affect.
- [ ] Support more than one independently scoped group in a proposition.
- [ ] Make mixed readings representable when one argument is collective and another distributive.
- [ ] Ensure controlled English preserves the selected reading.
- [ ] Reject structurally impossible targets rather than guessing.

---

## 9. Split counterfactuality from causality

Do not encode counterfactual conditional and causal relation as one primitive concept.

- [ ] Define counterfactual conditional semantics independently.
- [ ] Define causal relation semantics independently.
- [ ] Permit causal counterfactuals through composition rather than a fused primitive.
- [ ] Keep material implication distinct from both.
- [ ] Add examples of non-causal counterfactuals, causal actual claims, causal counterfactuals, and material implication.
- [ ] Reconsider the current `hip` surface root and migrate/replace it as needed.

---

## 10. Generic typed quantification

Quantification must not be artificially limited to `Entity` when the language has many first-class semantic types.

- [ ] Generalize universal/existential/counting quantification over supported type parameters.
- [ ] Allow quantified occurrences, numbers, intervals/temporal values, propositions, texts, collections, and entities where meaningful.
- [ ] Preserve binder locality and deterministic scope.
- [ ] Keep counted quantifiers compatible with the quantified domain.
- [ ] Ensure generator and English renderer retain explicit restriction/body structure.

---

## 11. Deterministic but usable reference design

Keep the 0/1/many no-ranking resolver, but improve explicit ways to identify a referent once `Entity` alone is too broad.

- [ ] Preserve exact aliases as a deterministic mechanism.
- [ ] Add explicit descriptive/qualified references that narrow candidates using stated predicates/types rather than salience guesses.
- [ ] Allow typed reference over non-Entity semantic values where useful.
- [ ] Define convenient exact reference to the immediately previous compatible utterance/value only when represented as an explicit structural context value, not a heuristic rank.
- [ ] Keep ambiguity visible when more than one compatible candidate remains.
- [ ] Ensure nested scope/frame accessibility remains deterministic.

---

## 12. Typed contextual defaults

Distinguish forbidden guessing from explicit use of shared context.

- [ ] Generalize context beyond `speaker`, `addressee`, and `now` into typed context values where justified.
- [ ] Candidate context roles include comparison standard, location, scale, reference interval, discourse target, and other formally defined values.
- [ ] A concise surface form may omit an argument only when the corresponding typed context lookup is part of the declared construction.
- [ ] Canonical semantics/provenance must record the context-derived value/source.
- [ ] Missing or multiply compatible context values must fail deterministically.
- [ ] No world model or statistical guess may supply context silently.

---

## 13. Unspecified intensity and bounded scalar semantics

Do not force false numeric precision for emotions/subjective states.

- [ ] Introduce a dedicated `Intensity` scalar/type with defined bounds/ordering.
- [ ] Allow an explicit unspecified intensity value.
- [ ] Permit a concise surface form for a subjective state without a numeric intensity when that means `unspecified<Intensity>`, not a guessed default number.
- [ ] Keep exact numeric intensity available when the speaker chooses it.
- [ ] Reject out-of-domain values such as arbitrary huge intensities if the scale is bounded.
- [ ] Apply the same design discipline to Probability and other bounded scalars.

---

## 14. Productive semantic derivation

Keep bare-root morphology, but add compositional semantic operators so vocabulary growth does not require a root for every predictable derivation.

Candidates include typed constructions equivalent to:

```text
person_who(P)
thing_that(P)
place_where(P)
property_of(...)
event/result/agent/patient derivations where semantically justified
```

- [ ] Derivations are semantic/syntactic constructions, not imported noun/verb/adjective inflection classes.
- [ ] Each derivation has one typed meaning and deterministic scope.
- [ ] Avoid derivations whose result depends on lexical/world knowledge.
- [ ] Compare corpus compression and usability before freezing the inventory.
- [ ] Keep manually authored roots for lexicalized concepts whose meaning is not compositionally recoverable.

---

## 15. Multi-part proper names

Proper names must support real multi-token names without forcing artificial lexical fusion.

- [ ] Define a structured proper-name payload with explicit boundaries.
- [ ] Support one-part and multi-part names.
- [ ] Preserve exact/manual Systean pronunciation data without guessing source-language pronunciation.
- [ ] Keep opaque quoted text distinct from proper-name structure.
- [ ] Preserve same-name referent ambiguity in discourse.
- [ ] Add round-trip examples for people, places, organizations, and technical/product names.

---

## 16. Human perceptual phonology for structural/high-frequency forms

Machine-decodable uniqueness is necessary but insufficient for high-frequency spoken grammar.

- [ ] Define a stronger perceptual-distance requirement for structural markers and high-frequency function roots.
- [ ] Audit pairs such as short CV/CVC forms separately from content vocabulary.
- [ ] Use phoneme/edit/confusion metrics only as a gate/support tool; final inventory remains manually authored.
- [ ] Add noise/confusion-oriented adversarial spoken tests.
- [ ] Change conflicting pre-1.0 forms rather than weakening the spoken-language invariant.
- [ ] Keep ordinary content-root similarity as warning-level unless it creates real segmentation/confusion risk.

---

## 17. Human-usable repair/history targets

Numeric utterance IDs remain an exact fallback but should not be the only practical repair mechanism.

- [ ] Provide explicit structural targets such as previous utterance/current commitment where deterministic.
- [ ] Allow exact aliasing of utterances/propositions for later repair.
- [ ] Consider quoted-target repair when it can be resolved exactly.
- [ ] Preserve numeric/history IDs for diagnostics and unambiguous fallback.
- [ ] Never select a repair target using recency ranking when more than one structural target is compatible.

---

## 18. Vocabulary balance / Everyday Systean audit

The current public vocabulary is heavily weighted toward subjective-state roots relative to ordinary action, relation, spatial, temporal, material, social, and technical vocabulary.

- [ ] Classify every public root by semantic/domain role.
- [ ] Measure vocabulary distribution; do not treat raw root count as sufficient everyday coverage.
- [ ] Build a representative everyday conversation/task corpus first.
- [ ] Identify missing primitive vs compositionally derivable concepts from that corpus.
- [ ] Expand manually authored vocabulary only where the corpus cannot express a concept compositionally and exactly.
- [ ] Preserve the subjective-state inventory where its distinctions remain justified; do not delete it merely to equalize counts.
- [ ] Validate introductions, requests, planning, location/movement, possession, social relations, objects/material properties, comparison, time, quantities, reasons/causes, learning/explanation, and basic technical discussion.
- [ ] Define an explicit acceptance threshold for “Everyday Systean” before 1.0.

---

## 19. Migration of existing vocabulary and docs

- [ ] Migrate all 175 current public roots/constructions through the redesigned type/occurrence model.
- [ ] Decide for every affected old root whether it is retained, redefined, split, or replaced.
- [ ] Bump compatibility epoch for intentionally incompatible semantic/surface changes.
- [ ] Generate an explicit pre-Phase-22 → Phase-22 compatibility report.
- [ ] Rewrite canonical examples whose semantics relied on old Proposition/Occurrence behavior.
- [ ] Remove Phase 20 hidden occurrence fixtures after real surface expressibility exists.
- [ ] Update controlled-English goldens from redesigned canonical semantics.
- [ ] Update all architecture/specification docs so no superseded ontology remains normative.

---

## 20. Redesign validation corpus

The redesign is accepted only from executable contrasts, not prose alone.

Required corpus families:

- [ ] event/process/state/activity vs proposition/assertion;
- [ ] temporal anchoring and aspect boundaries;
- [ ] subjective state vs assertion vs expression;
- [ ] unknown vs unspecified vs withheld vs queried value;
- [ ] generic/statistical/probability/frequency distinctions;
- [ ] set permutation identity vs sequence order;
- [ ] collective/distributive target ambiguity;
- [ ] material implication vs counterfactual vs causation;
- [ ] quantification over several semantic types;
- [ ] deterministic descriptive/reference resolution;
- [ ] typed contextual defaults and missing-context failure;
- [ ] exact vs unspecified intensity;
- [ ] semantic derivation contrasts;
- [ ] multi-part proper names;
- [ ] spoken perceptual-confusion adversarial cases;
- [ ] human repair/history targeting;
- [ ] representative everyday dialogue/task corpus.

For every changed subsystem require:

- [ ] canonical typed semantics golden;
- [ ] surface parse golden;
- [ ] canonical generation golden;
- [ ] controlled-English golden;
- [ ] ambiguity/error golden where applicable;
- [ ] native/WASM parity;
- [ ] documentation example coverage.

---

## Completion criteria

Phase 22 is complete only when:

- [ ] no ordinary action/aspect/time example depends on host-level occurrence injection;
- [ ] no information-status marker doubles as an interrogative variable;
- [ ] formal semantic roles are no longer represented by arbitrary `Entity` where a genuine sort is required;
- [ ] subjective states are not propositions by subtype accident;
- [ ] set/list/group semantics match their advertised identity laws;
- [ ] collective/distributive scope has an explicit target;
- [ ] counterfactuality and causality are independently expressible;
- [ ] quantification works over the intended typed domains;
- [ ] contextual omission is explicit in canonical semantics and never guessed;
- [ ] everyday corpus demonstrates practical expressiveness without hidden host semantic injection;
- [ ] all normative documentation agrees with the redesigned executable package;
- [ ] `cargo test --workspace`, whole-language check, WASM/browser parity, controlled-English goldens, and spoken ambiguity suites pass.

Completion result: the semantic model itself is coherent enough to build the public learning/analyzer UX on top of it and to approach a real 1.0 compatibility freeze.
