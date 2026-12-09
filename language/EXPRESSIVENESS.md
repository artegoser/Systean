# What Systean can express

Systean can compose new predicates and terms within its existing grammar. Its Boolean operators can express every finite truth table in the abstract. The current grammar also has structural limits. Some sentences need two independently bound participants, two requested values, or a question embedded inside another sentence. Adding ordinary roots leaves those limits in place.

## A proof for Boolean statements

Take a finite list of statements `P₁` through `Pₙ`, each with a classical truth value. To express a given truth table, write one clause per row whose output is true. In that clause, use `Pᵢ` when its input is true and `ne ki Pᵢ ku` when its input is false. Join those literals with `va`, enclose the clause in `ki … ku`, then join the row clauses with `zo`. Exactly one row clause can hold for a given input, and that clause exists exactly when the requested output is true. For the all-false table, use `ne ki P zo ne ki P ku ku`. [Disjunctive normal form](https://plato.stanford.edu/entries/logic-propositional/)

The test generates all 256 functions of three inputs. It reparses the canonical written and phoneme forms, then evaluates their common tree against all eight inputs per function. That is 2,048 truth-table comparisons. The proof uses the classical meanings of `ne`, `va`, and `zo`. The engine produces trees and leaves their real-world truth to the interpretation of the statements. [Truth-table test](../crates/systean-core/tests/stress/mod.rs)

The construction grows with the number of rows. The current parser limits one sentence to 1,024 tokens and recursive parsing to 96 levels. It also rejects a direct assertion such as `Mi viv va mi ne viv.` The equivalent all-false construction `Ne ki mi viv zo mi ne viv ku.` is accepted, as is reporting the contradictory belief with `Mi bel ki mi viv va mi ne viv ku.`

## What adding words buys

The lexicon extension test loads `beki` (welcome), `sestra` (the contextually designated sister of someone), and `transa` (a five-argument transfer) into a temporary in-memory lexicon. All use the existing syntax. `Na Vera transa hleb na Lani ki na Mari sestra ku 2028-02-29T08:30:00Z.` supplies the coordinator, item, old holder, new holder, and UTC instant. The test checks the argument structure and both canonical forms. This demonstrates that a new relation can take a composed entity and a date-time as ordinary arguments. [Lexicon extension test](../crates/systean-core/tests/language.rs)

The following gaps need a grammatical mechanism for a direct, reusable expression:

| Intended expression | What the current parser does |
| --- | --- |
| Each person meets at least one person. In the relation `meet(x, y)`, `x` is bound by the outer quantifier and `y` by the inner one. | `Ra ki ref per imp mu ki ref per va ref mit ref ku ku.` makes both argument occurrences of `ref` refer to the inner `y`. The tree expresses that every person satisfies the condition that some person meets themself. The same limitation applies if `mit` is replaced by a new binary root. The current English renderer makes `meets that entity` easy to misread here. |
| Who sends “privet” to whom? | `Ke kesi vestel “privet” kesi?` is rejected. One question can ask for one typed slot. Two separate questions do not in general preserve the requested pairing between senders and recipients. |
| I asked whether you hear me. | A frame such as `ask(Entity, Utterance)` still cannot consume `ki ke tu audi mi ku`. `ke` is available only in the outer expression. `Mi gov “ke tu audi mi”.` can report the wording as text. It has no question tree in the quoted slot. |

Imagine two people who meet each other and never meet themselves. The intended statement holds, while the self-meeting reading fails. A direct first-order encoding needs to keep the two variables distinct under nesting. This counterexample concerns compositional translation using the existing variable syntax. It leaves open specialized encodings with richer data representations. A new root that abbreviates the entire quantified condition gives a way to state that one condition and moves its internal structure into the dictionary definition. [First-order syntax](https://plato.stanford.edu/entries/logic-classical/)

## Where the distinctions help a reader

| Systean | What the words fix explicitly |
| --- | --- |
| `Mi ne bel ki tu viv ku.` / `Mi bel ki tu ne viv ku.` | The first denies the belief. The second asserts a belief with negative content. |
| `Mi mit tu aro 2028-02-29 va tu rabot.` / `Ki mi mit tu va tu rabot ku aro 2028-02-29.` | In the first only the meeting has the date. In the second the date applies to both activities. |
| `Na Vera don hleb na Niko.` / `Na Niko don hleb na Vera.` | The names keep their roles through word order, even when both participants are of the same type. |
| `Mi amori tu forte.` / `Mi afek tu forte.` / `Mi romat tu forte.` | Lasting attachment, affection, and romantic attraction are separate claims. Omitting `forte` makes the claim moderate. `Mi ne romat tu.` denies moderate romantic attraction specifically. |

The first two distinctions also come through in carefully written English. An advantage of Systean is that its short scope markers require the speaker to choose. That can make a technical instruction or a report easier to check. It can also make informal conversation more deliberate, especially where politeness or affection relies on leaving details open.

### Time and tense

Systean verbs currently have no tense forms. `Mi mit tu.` leaves the time of the meeting open. `Mi mit tu aro nau.` places it at the moment of speaking. `Mi mit tu aro 2028-02-29.` places it on February 29, 2028. The calendar date alone carries no past or future relationship to the utterance. A clause such as `2028-02-29 aft nau` can state that relationship explicitly. Systean has no built-in clause operator for an unspecified past or future time.

In `Mi mit tu aro 2028-02-29 va tu rabot.`, the meeting has a specified date. The time of the work remains open. The current English rendering uses “I meet you … and you work.” English needs finite verb forms for that rendering, and its simple present can make a tense-neutral Systean clause sound habitual or current. Assigning a date and requiring a tense choice are different guarantees. The grammar provides the first and lets the speaker leave the second open.

Past and future can be expressed by new reusable prefix words with one `Proposition` argument. Their definitions can place the event or state before or after the utterance instant without demanding an exact date. Temporary lexicon entries `preter` and `futur` round-tripped under negation, questions, and belief. Generated English still needs work. For instance, the test template “previously, {0}” gives “Previously, I meet you.”

A short connected example with a timed appointment, a message, and two references:

> Na Vera mit na Niko aro 2028-02-29T08:30:00Z. Tara vestel “privet” na Vera. Ela ne rabot.
>
> Vera meets Niko at 08:30 UTC on February 29, 2028. Niko sends “privet” to Vera. Niko does not work.

Here `tara` refers to Niko as the named counterpart in the first sentence. `ela` then picks up Niko as the subject of the second. `Tara rabot.` alone is rejected. After an otherwise identical sentence naming Mari instead, the same words refer to Mari. The full interpretation needs the preceding sentence, and `mi`, `tu`, and `nau` need the utterance context.

The dialogue corpus has 72 cases, with coverage for numbers, Unicode quotations, and malformed input elsewhere in the test suite. English is a separate quality check. `Mi kupi hleb hip tu don voda mi.` has an explicit counterfactual tree. Its current English output ends with “then you give water to me would follow.” The readable target is “If I were to buy bread, you would give me water.” [Dialogue corpus](corpus/dialogues.tsv)

## How the written and spoken forms hold up

The alphabet has 5 vowels and 17 consonants with distinct phonemes in the engine. Stress is initial on multisyllabic words. These examples show where the inventory feels light and where it asks more of the speaker:

| Written | Engine phonemes | Feature to listen for |
| --- | --- | --- |
| `Mi amori tu forte.` | `/mi ˈamori tu ˈforte/` | Two short words alternating with vowel-rich words carrying initial stress. |
| `Na Vera don hleb na Niko.` | `/na ˈvera don xleb na ˈniko/` | The names are easy to pick out on the page. `hleb` introduces the cluster `/xl/`. |
| `Mi skrib “privet” va tu jdi mi.` | `/mi skrib sit ˈprivet tis va tu ʐdi mi/` | `/skr/` and `/ʐd/` are dense onsets, and the quote boundaries are pronounced. |
| `Ne ra per viv.` / `Ke ra per viv?` | `/ne ra ki ref per imp ref viv ku/` / `/ke ra ki ref per imp ref viv ku/` | Changing one consonant turns “Not everyone is alive” into “Is everyone alive?” |

Among the 220 dictionary headwords, 198 canonical spellings are at most five letters long. There are 213 with no run of more than two consonants. The seven with a three-consonant run are `anks`, `dispne`, `skrib`, `stres`, `surpri`, `tekst`, and `tirst`. There are 79 one-letter substitution pairs, including `ne`/`ke` and `va`/`ra`. These counts use `pronounced_as` when supplied and exclude structural markers defined outside `[words]`, proper names, and written unit symbols. For this inventory, the one-letter pairs are also one-phoneme pairs. The counts measure spelling and sound structure. They do not measure intelligibility at conversational speed.

The speech engine assumes audible word boundaries. `nau` and `na U` yield `/ˈnau/` and `/na u/`, which have the same sequence of segmental phonemes when boundaries and stress are removed. A listener still has timing and stress cues. The software’s round trip verifies the spaced phoneme transcription. Actual listeners would need to distinguish those cues in continuous speech.

Long literals are the biggest difference between the page and the phoneme line. `Mi mit tu aro 2028-02-29.` uses five written tokens and sixteen phoneme tokens. Changing lowercase `“privet”` to exact `“Privet”` in the quote example expands the line from nine to fifty-one phoneme tokens. The Workbench’s readable pronunciation guide keeps the literal visible, while the exact encoding remains available separately.

These observations support short, readable everyday phrases, with clear costs for heavy grouping, exact literal spelling, and closely related short markers. Preference for the sound is a human judgment. A listening trial would need independent readers and listeners, both practiced and new to the language. The useful measures are word and marker identification, correct recovery of scope and participants, and naturalness ratings for recorded dialogue. An exact transcript round trip and a listening trial answer different questions.

## Reproduce the checks

```sh
cargo test -p systean-core --test language
cargo run --bin systean -- analyze 'Ra ki ref per imp mu ki ref per va ref mit ref ku ku.'
cargo run --bin systean -- analyze 'Ke kesi vestel “privet” kesi?'
cargo run --bin systean -- analyze 'Mi kupi hleb hip tu don voda mi.'
cargo run --bin systean -- speak 'Mi skrib “Privet” va tu jdi mi.'
```

Phonotactic counts can be recomputed from the canonical spellings with Python 3.11 or later:

```python
from itertools import combinations
from pathlib import Path
import re
import tomllib

words = tomllib.loads(Path("language/lexicon.toml").read_text())["words"]
forms = [word.get("pronounced_as", root) for root, word in words.items()]
print(len(forms), sum(len(word) <= 5 for word in forms))
print(sorted(word for word in forms if re.search(r"[^aeiou]{3}", word)))
print(sum(len(a) == len(b) and sum(x != y for x, y in zip(a, b)) == 1
          for a, b in combinations(forms, 2)))
```
