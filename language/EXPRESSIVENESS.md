# What Systean can express

Systean gives accepted text a typed tree. Both canonical forms must recover that tree. Speaker, addressee, utterance time, and explicit discourse references still use their stated context. The English renderer and real listeners are separate checks on how well the meaning comes through.

## Composing statements

For a Boolean truth table, write a clause for each row whose output is true. Use the statement itself for each true input and `ne ki … ku` for each false input. Join the row's literals with `va`, group the row with `ki … ku`, and join the rows with `zo`. Exactly the row matching the input can hold. The always-false case can use `ne ki mi viv zo mi ne viv ku`. This construction gives every finite truth table in the abstract. The engine has a 1,024-token limit per sentence and a recursive parsing limit of 96 levels. It rejects a direct assertion such as `Mi viv va mi ne viv.` [Disjunctive normal form](https://plato.stanford.edu/entries/logic-propositional/)

The test generates all 256 three-input truth functions, round-trips both canonical forms, and evaluates the resulting tree on all eight inputs. It checks 2,048 truth values. [Executable checks](../crates/systean-core/tests/stress/mod.rs)

## Composing quantified relations

A relational first-order formula can be mapped to the grammar within the parser limits. Map constants to `na` names and relations to predicates with typed argument slots. Give each bound variable a distinct label. Map universal and existential binding to `ra na Label ki … ku` and `mu na Label ki … ku`, and use `ref na Label` at each variable occurrence. Compose the resulting clauses with the Boolean operators above. A reusable predicate for identity can supply equality if it is needed. This construction covers relational formulas with constant and variable terms. It makes no claim about all of natural language. [First-order syntax](https://plato.stanford.edu/entries/logic-classical/)

For “each person meets at least one person,” a test uses the following expression:

> Ra na Vero ki ref per imp mu na Niko ki ref per va ref na Vero mit ref na Niko ku ku.

The meeting tree contains `ref na Vero` and `ref na Niko` as separate arguments. Without the labels, both occurrences of bare `ref` would refer to the innermost quantifier. Duplicate visible labels and references outside their scope are rejected. The labels serve as local variables, while `na Vero` without `ref` in a normal participant slot names a particular entity.

The lexicon extension test loads a new five-argument transfer predicate and a new entity-valued term meaning “the sister of.” The new term fills the recipient slot and a UTC instant fills the fifth slot. The existing engine composes and round-trips both. [Lexicon extension test](../crates/systean-core/tests/language.rs)

## Conversation

| Systean | English |
| --- | --- |
| `Mi ne bel ki tu viv ku.` | I do not believe that you are alive. |
| `Mi bel ki tu ne viv ku.` | I believe that you are not alive. |
| `Ke kesi vestel “privet” kesi?` | Who or what sends “privet” to whom or what? |
| `Pre mi asker ki ke tu audi mi ku.` | I asked whether you hear me. |
| `Mi kupi hleb hip tu don voda mi.` | If I bought bread, you would give water to me. |

The first pair fixes whether negation belongs to the belief or its content. A single predicate can request multiple typed slots together, preserving their pairing. A reported question has its own scope. Multiple requested slots spread across different predicates still require a fuller construction. The dialogue tests also cover roles across sentences, degrees of feeling, quantities, and corrections. [Dialogue corpus](corpus/dialogues.tsv)

## Calendar and tense

`Pre mi mit tu.` means “I met you.” `Pos mi mit tu.` means “I will meet you.” These forms need one marker each. The bare verb leaves time open. Adding `aro` gives a time, and its syntactic scope determines which clauses share that time.

| Systean | Meaning |
| --- | --- |
| `Mi mit tu aro di -3.` | I met you three calendar days ago. |
| `Mi mit tu aro di +4.` | I will meet you four calendar days from today. |
| `Na Vera mit na Niko aro 29 fevral 2028 at 8:30 utu.` | Vera meets Niko at 08:30 UTC on February 29, 2028. |
| `Mi rabot aro doman at 8:30 til 9:15 utu+3.` | I will work tomorrow from 8:30 to 9:15 UTC+3. |

The five common relative days are `preyeri` (the day before yesterday), `yeri` (yesterday), `odi` (today), `doman` (tomorrow), and `posdoman` (the day after tomorrow). `di` uses an explicit sign for other offsets. Days and clock values default to the speaker’s local time. If an offset is supplied, the relative day is reckoned in that zone. Only fixed calendar times with explicit offsets normalize to UTC. The analyzer keeps speaker-local dates and times as values tied to the utterance, independently of the browser and server clocks. The calendar validates leap days, 24-hour times, offsets, and interval order.

## Sound and legibility

Every dictionary key is the word's spelling. The alphabet supplies a distinct phoneme for each of its 22 letters. First-syllable stress and word boundaries remain part of the phoneme convention. The seventeen consonants include the sounds in `hleb`, `jdi`, and `tekst`. Clusters alone give no evidence that these words need respelling.

A date-only example, `Mi mit tu aro 29 fevral 2028.`, has eight phoneme tokens. The earlier digit-by-digit rendering of the same statement had sixteen. `Mi skrib “Privet” va tu jdi mi.` has ten phoneme tokens instead of fifty-one. It uses `kapi` and reads the quoted word directly. For mixed Unicode, `liter` spells one Unicode character per group of consonant–vowel syllables. The phoneme form preserves case, spaces, and punctuation.

The audited dictionary has 228 headwords. Of those, 204 are five letters or shorter. `ne` and `ke` remain a minimal pair. `nau` and `na U` remain distinguishable in the phoneme transcription through stress and boundaries. Conversation requires listeners to pick up those cues. The software checks the transcription and the letter mapping, and a listening trial is needed to measure intelligibility at speed and sound preference.

## Expressiveness index

For two batches with the same meanings, divide the old token total by the new total and multiply by 100. A score of 100 means the lengths match. Measure written words and phoneme tokens separately. Vowel counts give an additional estimate of syllable load. The baseline uses the canonical output at `f43779b`. These scores describe the sampled constructions and do not measure perceived naturalness.

| Expression | Written words | Phoneme tokens | Vowels in phoneme form |
| --- | ---: | ---: | ---: |
| `Ra per viv.` | 8 → 3 | 8 → 3 | 8 → 3 |
| `Rov 12 per viv.` | 9 → 4 | 12 → 6 | 14 → 7 |
| `Mi bel tu viv.` | 6 → 4 | 6 → 4 | 6 → 4 |
| `Mi satis ki tu felis ku forte.` | 7 → 7 | 7 → 7 | 10 → 10 |
| `Na Vera reserva 12 na Aero-Ekspres.` | 6 → 6 | 11 → 10 | 20 → 18 |
| `1000005` | 1 → 1 | 9 → 3 | 11 → 5 |
| `0.7` | 1 → 1 | 5 → 3 | 6 → 3 |
| **Total** | **38 → 26** | **58 → 36** | **75 → 50** |

Against baseline 100, this sample scores **146 in writing** and **161 in speech**. It targets constructions where the old renderer added length. `Ra per viv` already had one grammar rule for the class and its shared subject. The serializer now uses that rule in both forms. A final clause in a verb frame can also keep its existing scope with fewer group markers. `mega uno pent` reads the exact number `1000005` through the existing numeral grammar.

The engine reparses each shorter candidate and checks that every argument and operator matches the original tree. `Mi satis ki tu felis ku forte` keeps its brackets because `forte` belongs to the outer feeling. Adjacent numbers retain explicit boundaries when a decimal reading would absorb the next value. The benchmark counts use canonical output from the CLI. [Compact-form checks](../crates/systean-core/tests/stress/mod.rs) · [Numeric boundary check](../crates/systean-core/tests/language.rs)

## Reproduce the checks

```sh
cargo test --workspace
cargo run --bin systean -- analyze 'Ra na Vero ki ref per imp mu na Niko ki ref per va ref na Vero mit ref na Niko ku ku.'
cargo run --bin systean -- analyze 'Mi rabot aro doman at 8:30 til 9:15 utu+3.'
cargo run --bin systean -- speak 'Mi skrib “Privet” va tu jdi mi.'
```
