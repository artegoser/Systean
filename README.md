# Systean

**Unambiguity in every aspect.**

Systean uses the same grammar for writing and speech. The Rust engine gives an accepted expression one typed meaning, a canonical written form, a phoneme transcription, and a readable English translation. The terminal and website use the same engine.

Chumsky recognizes words, punctuation, and quotations and records their source spans. The grammar uses the lexicon to resolve argument types and precedence. `clap` handles terminal commands, and Ariadne highlights exactly where the input needs a correction.

## Try it

```sh
cargo run --bin systean -- analyze 'Ke tu audi mi?'
cargo run --bin systean -- english 'Mi amori tu forte.'
cargo run --bin systean -- speak 'Na Artemi-Ivanov vedi na Mari.'
cargo run --bin systean -- hear 'ke tu audi mi'
cargo run --bin systean -- --help
```

| Systean | English |
| --- | --- |
| `Sal.` | Hello. |
| `Mi vedi tu.` | I see you. |
| `Mi ne vedi tu.` | I do not see you. |
| `Ke tu vedi kesi?` | Who or what do you see? |
| `Mi gov “hello”.` | I say “hello”. |
| `Mi ne amori tu.` | I do not feel a moderate lasting attachment to you. |
| `Mi amori tu forte.` | I feel a strong lasting attachment to you. |
| `Mi romat tu forte.` | I feel a strong romantic attraction to you. |

## Grammar

- A predicate normally follows its first argument. The lexicon specifies the remaining arguments in order. `Mi don sol tu` identifies the giver, item, and recipient in that order. Every required slot must be filled.
- `ke` introduces a question. `kesi` asks for the value of one typed slot. `unk` describes something unknown to an explicit person. A question may contain an unknown value without requesting it.
- `ne` applies to the following predicate or grouped clause. The shorter `mi ne vedi tu` has the same scope as `ne mi vedi tu`. `ki … ku` makes grouping explicit. The grammar uses the binding strengths in the lexicon and groups operators of equal strength from the left.
- `mi`, `tu`, and `nau` denote the current speaker, addressee, and utterance instant. `ref` denotes the entity bound by the innermost quantifier. A proper name or another explicit expression is required outside that scope. A name is a designation in the conversation. Distinct people who share a name need distinct designations, such as `na Mari-Ivanov` and `na Mari-Petrov`.
- `aro` anchors a clause to a stated date, instant, or interval. `aro nau` places it at the moment of speaking. An unanchored clause leaves its time open. The verb itself carries no past, present, or future form.
- Subjective words select the kind of feeling. `amori` expresses lasting attachment, `romat` romantic attraction, and `afek` affection. The qualitative degrees in order are `leto` (mild), `moder` (moderate), `forte` (strong), and `vasto` (intense). Leaving the degree off the end of a predicate supplies `moder`, including in questions and under `ne`. An explicit degree applies to the closest predicate that can take it. To give a degree to an outer predicate, close the inner one with `ki … ku` first. Numeric degrees from zero to one use a separate scale.

## References across sentences

`Na Vera vedi na Niko. Tara rabot.` means “Vera sees Niko. Niko works.” `tara` refers to the previous clause’s single named counterpart. `ela` refers to the previous sentence’s named subject or the topic explicitly set with `top`. A resolved reference can serve as a participant in the next sentence. When the preceding sentence leaves the target unclear, use its name.

The Workbench accepts full text separated by sentence punctuation. In phoneme input you can separate sentences with `du`. The `discourse` CLI reads one expression per line. Every relative reference requires the preceding sentence. `ret`, `kor`, and `klar` require that sentence to make a statement, and entity references require a single clear target.

## Writing and speech

Capitalization and commas help readers. The grammar takes its question, scope, and reference cues from words. Written quotation marks correspond to spoken `sit … tis`. Plain quoted words can be pronounced directly. Exact foreign characters, punctuation, and spaces can be spelled with the `liter` construction. Written name parts use hyphens, and spoken name parts use `noma`. The older spellings `vid` and `aud` are accepted and normalize to `vedi` and `audi`.

Pronunciation is defined over sequences of phonemes with audible word boundaries. Spaces in the phoneme transcription represent those boundaries. A token can be pronounced as one continuous word, and speakers keep a boundary audible wherever two words would otherwise merge. Lexical stress falls on the first syllable, marked with `ˈ` on words of more than one syllable. The engine requires both canonical forms of an accepted expression to recover its original tree. Whether near-sounding forms remain easy to distinguish at conversational speed is a separate listening question.

The [expressiveness audit](language/EXPRESSIVENESS.md) gives the Boolean proof, examines structural limits, and compares real examples in writing, speech, and English.

## Add a word

[`language/lexicon.toml`](language/lexicon.toml) is the source for grammar marker spellings, word definitions, argument types, alternative forms, and English. The letter-to-sound mapping lives in [`language/alphabet.toml`](language/alphabet.toml).

A regular verb uses `takes` for the argument types in sentence order. For example, `takes = ["Entity", "Intensity"]` asks for an entity before the predicate. The degree follows the predicate and uses the lexicon’s `default_intensity` when omitted. The definition explains what each participant does. In an English template, `{0}` is the first argument, `{1}` is the second, and `{verb}` is the inflected English verb.

```toml
[words.mit]
gloss = "meet"
definition = "The first person and the second person come together in person."
result = "Proposition"
takes = ["Entity", "Entity"]
verb = "meet"
english = "{0} {verb} {1}"
```

Add a real sentence and its English rendering to [`language/corpus/dialogues.tsv`](language/corpus/dialogues.tsv). The tests reparse both generated forms and compare the resulting tree and English to the original. [`language/corpus/roots.tsv`](language/corpus/roots.tsv) exercises the original vocabulary. [`language/corpus/rejected.tsv`](language/corpus/rejected.tsv) covers incomplete expressions and invalid constructions.

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run --bin systean -- check
cd site
pnpm check
pnpm build
```
