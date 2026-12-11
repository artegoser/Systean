# What Systean can express

Systean gives accepted text a typed tree. Both canonical forms must recover that tree. Speaker, addressee, utterance time, and explicit discourse references still use their stated context. The English renderer and real listeners are separate checks on how well the meaning comes through.

The round-trip guarantee is a property of the specified tokenization, parser, and checked renderers. It assumes the same lexicon and the same discourse context. A tree can identify a proposition while leaving its truth dependent on the world. Different trees can have the same truth conditions, as with renamed bound variables or a set written in the opposite order. The contradiction diagnostic recognizes selected equivalences when comparing direct assertions. The finite-model results below test truth conditions independently of the parser's acceptance decisions. [Syntax and model-theoretic semantics](https://plato.stanford.edu/entries/logic-classical/)

## Composing statements

For a Boolean truth table, write a clause for each row whose output is true. Use the statement itself for each true input and `ne ki … ku` for each false input. Join the row's literals with `va`, group the row with `ki … ku`, and join the rows with `zo`. Exactly the row matching the input can hold. The always-false case can use `ne ki mi viv zo mi ne viv ku`. When a direct conjunction would trigger the contradiction check, express it as the negation of the disjunction of its negated operands. This is equivalent by De Morgan's law. The construction gives every finite truth table in the abstract. Each checked form has a limit of 1,024 grammar tokens and 96 levels of recursive parsing. A sentence ending is outside the token count. [Disjunctive normal form](https://plato.stanford.edu/entries/logic-propositional/)

The test generates all 256 three-input truth functions, round-trips both canonical forms, and evaluates the resulting tree on all eight inputs. It checks 2,048 truth values. [Executable checks](../crates/systean-core/tests/stress/mod.rs)

`ver P` and `P` are true in the same interpretations. `fal P` and `ne P` are true exactly where `P` is false. The forms retain their lexical identity for emphasis. The check for direct contradictory assertions uses their shared truth conditions, including when both claims are anchored to the same instant.

## Composing quantified relations

A relational first-order formula can be mapped to the grammar within the parser limits. Map constants to `na` names and relations to predicates with typed argument slots. Give each bound variable a distinct label. Map universal and existential binding to `ra na Label ki … ku` and `mu na Label ki … ku`, and use `ref na Label` at each variable occurrence. Compose the resulting clauses with the Boolean operators above. A reusable predicate for identity can supply equality if it is needed. This construction covers relational formulas with constant and variable terms. It makes no claim about all of natural language. [First-order syntax](https://plato.stanford.edu/entries/logic-classical/)

For “each person meets at least one person,” a test uses the following expression:

> Ra na Vero ki ref per imp mu na Niko ki ref per va ref na Vero mit ref na Niko ku ku.

The meeting tree contains `ref na Vero` and `ref na Niko` as separate arguments. With bare `ref`, both arguments would refer to the innermost quantifier. The nested label `Niko` is available only within its body. A plain name such as `na Vero` in a participant slot names an entity directly. Renaming a local label preserves what its quantifier asserts, including when the analyzer compares a claim with its negation.

For an entity class, `ra` with that class quantifies over each member, so it matches quantification over all entities with the class as the antecedent of `imp`. A named class under `mu`, `rov`, `mini`, or `maks` limits the candidates counted. This matches placing the class test in a conjunction with the body. The contradiction check compares those equivalent forms while keeping track of which quantifier binds each reference.

The scope of a count can change the truth value. Suppose two people are alive and the speaker is off work. `Maks 1 per viv va mi rabot.` is false because it asserts both a limit on the number of people alive and that the speaker works. `Maks 1 ki ref per va ki ref viv va mi rabot ku ku.` is true because zero people satisfy the whole condition. The English preview marks that condition as a unit. The independent model check evaluates thirteen expressions over 66,064 interpretations with one to three entities. It compares the parsed trees with separately written truth conditions for Boolean scope, class restriction, counting, nesting, and argument order. [Executable model check](../scripts/audit-logic.py) · [First-order semantics](https://plato.stanford.edu/entries/logic-classical/)

### Probability and truth

`prob` uses one probability model supplied by the utterance context. `Mi viv prob 0.6 va mi viv prob 0.4.` therefore gives two different probabilities to the same proposition, and the analyzer rejects the two direct assignments. A later utterance can use a revised model. Comparing distinct models in one sentence would require an explicit way to select the model for each assignment.

Probability one still leaves logical possibilities. In a two-world model with all the mass on the first world, an event that holds only in the first world has probability one. If the second world is actual, the event is false there. The engine keeps a claim about a model's probability distinct from an assertion of the proposition itself.

The lexicon extension test loads a new five-argument transfer predicate and a new entity-valued term meaning “the sister of.” The new term fills the recipient slot and a UTC instant fills the fifth slot. The existing engine composes and round-trips both. [Lexicon extension test](../crates/systean-core/tests/language.rs)

## Conversation

| Systean | English |
| --- | --- |
| `Mi ne bel ki tu viv ku.` | I do not believe that you are alive. |
| `Mi bel ki tu ne viv ku.` | I believe that you are not alive. |
| `Kes kesi vestel “privet” kesi?` | Who or what sends “privet” to whom or what? |
| `Pre mi asker ki kes tu audi mi ku.` | I asked whether you hear me. |
| `Mi kupi hleb hip tu don voda mi.` | If I bought bread, you would give water to me. |

The first pair fixes whether negation belongs to the belief or its content. A single predicate can request multiple typed slots together and include an open time, as in `Kes kesi mit tu aro kesi?` A reported question has its own scope. Multiple requested slots spread across different predicates require a fuller construction. The dialogue tests also cover roles across sentences, degrees of feeling, quantities, and corrections. [Dialogue corpus](corpus/dialogues.tsv)

### Collection identity

`Na Vera set na Niko` and `Na Niko set na Vera` name the same set. A duplicated member contributes once. A nested set contributes as a member in its own right, so `ki na Vera set na Niko ku set na Kasa` and `na Vera set ki na Niko set na Kasa ku` can denote different sets. The comparison used for focus and contradictions follows membership while the written and spoken forms retain the order of the original mentions.

### Lexical distinctions

`sol` denotes the primary star of a planetary system. The system can be established in context. `na Sol` is a name introduced by the speaker. The dictionary distinguishes `aft`, which orders temporal values, from `dopo`, which orders the boundaries of occurrences.

Feeling roots specify what the person experiences. Degrees express strength within that kind. A mild degree of one feeling and a strong degree of another can coexist. Numeric zero is the lower endpoint of the named feeling's scale. An `eni` clause asks for or asserts the presence of some degree, so negating it denies the feeling at every degree. A conversion between numeric and qualitative scales would need a shared calibration. A baseline trait and a current state remain separate, as in `libid` and `eruz`.

## Calendar and tense

`Pre mi mit tu.` means “I met you.” `Pos mi mit tu.` means “I will meet you.” These forms need one marker each. The bare verb leaves time open. Adding `aro` gives a time, and its syntactic scope determines which clauses share that time.

| Systean | Meaning |
| --- | --- |
| `Mi mit tu aro di -3.` | I met you three calendar days ago. |
| `Mi mit tu aro di +4.` | I will meet you four calendar days from today. |
| `Na Vera mit na Niko aro 29 fevral 2028 at 8:30 utu.` | Vera meets Niko at 08:30 UTC on February 29, 2028. |
| `Mi rabot aro doman at 8:30 til 9:15 utu+3.` | I will work tomorrow sometime between 8:30 and 9:15 UTC+3. |

The five common relative days are `preyeri` (the day before yesterday), `yeri` (yesterday), `odi` (today), `doman` (tomorrow), and `posdoman` (the day after tomorrow). `di` uses an explicit sign for other offsets. Days and clock values default to the speaker’s local time. If an offset is supplied, the relative day is reckoned in that zone. Only fixed calendar times with explicit offsets normalize to UTC. The analyzer keeps speaker-local dates and times as values tied to the utterance, independently of the browser and server clocks. The calendar validates leap days, 24-hour times, offsets, and interval order.

After `til`, a bare clock shares the starting date. A relative day marker or a day followed by a month starts a full ending date. These cues distinguish the alternatives in both forms. The local interval from `29 fevral 2028 at 23:00` to `1 marte 2028 at 1:00` crosses midnight. Two date-only endpoints select their local midnights. An independent comparison with Python's calendar arithmetic checked 220 offset instants and 22 cross-date local intervals across leap days, century boundaries, and offset extremes.

An unzoned spoken clock can take an optional seconds field, so a following count or date may start with a sound that also reads as seconds. A predicate introduced by a lexicon extension can put either value next to a clock. When the short form fails to recover the original arguments, the explicit form encloses the time in `ki … ku`. This preserves the distinction between a count of three and three seconds past the minute.

### Time values and negation

A temporal value denotes a set of instants relative to the utterance context. A date denotes its civil day. A local clock reading can match zero, one, or several instants. A local window includes instants whose civil readings fall from its start up to its exclusive end. `ante` and `aft` order every instant of one nonempty set against every instant of the other nonempty set. `pot` says the first set is nonempty and contained in the interval.

For example, the Berlin civil window from 02:10 to 02:20 contains no instants on March 29, 2026. On October 25, 2026, its two parts begin at 00:10 UTC and 01:10 UTC. Looking up the same readings in the zone's offset history distinguishes these cases.

`P aro T` asserts that `P` holds at some instant denoted by `T`. Tense further restricts that choice in the same scope. An event predicate can hold while a corresponding occurrence takes place. An anchor on an event comparison chooses an instant of the first occurrence, and `dopo` still compares the occurrences' boundaries.

The scope of negation matters. Suppose a window contains two instants and the speaker works at only the first. Both `Mi rabot aro T` and `Mi ne rabot aro T` are true, since each has a different instant as a witness. `Ne ki mi rabot aro T ku` is false in that model. When `T` gives one exact instant, the two positions of negation have the same truth conditions. This explains why the contradiction check can compare opposite claims anchored to `nau` or the same offset instant.

A time anchor over a conjunction requires a shared instant. `Pre mi rabot va pos tu rabot.` makes two claims with separate times. Wrapping that conjunction in `ki … ku` and attaching `aro odi` would require one instant both before and after the utterance. The same temporal reasoning rejects an event asserted to occur tomorrow as the earlier operand of `dopo` when the later occurrence is already past or active now.

## Sound and legibility

Every dictionary key is the word's spelling. The alphabet supplies a distinct phoneme for each of its 22 letters. First-syllable stress and word boundaries remain part of the phoneme convention. The seventeen consonants include the sounds in `hleb`, `jdi`, and `tekst`. Clusters alone give no evidence that these words need respelling.

A date-only example, `Mi mit tu aro 29 fevral 2028.`, has eight phoneme tokens. The earlier digit-by-digit rendering of the same statement had sixteen. `Mi skrib “Privet” va tu jdi mi.` has ten phoneme tokens instead of fifty-one. It uses `kapi` and reads the quoted word directly. For mixed Unicode, `liter` spells one Unicode character per group of consonant–vowel syllables. The phoneme form preserves case, spaces, and punctuation.

The dictionary used for the original length sample had 228 headwords. Of those, 204 were five letters or shorter. `nau` and `na U` remain distinguishable in the phoneme transcription through stress and boundaries. Conversation requires listeners to pick up those cues. The software checks the transcription and the letter mapping. A listening trial can measure intelligibility at speed.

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

## Language design constraints

For a given utterance context, a sentence should give the listener one clear commitment. The commitment can leave details open. “I leave after you arrive” settles the order while leaving the clock times open. Recoverable information can be shared across clauses or sentences. The grammar should supply a unique rule for that recovery. [Context and communicative efficiency](https://dspace.mit.edu/entities/publication/62f7e6a1-8626-4d71-8a62-337b550fb7ce)

### Share a role within a coordination

`Na Vera-Petrova rabot va bibe voda.` uses six written words and eight spoken words. Giving the subject twice takes eight written words and twelve spoken words. Both forms parse to the same tree. A clause that begins with an ordinary verb after `va` inherits the eligible entity in the preceding clause’s subject slot, so `Na Vera vedi na Niko va rabot.` says Vera works. A new explicit subject takes over for the rest of that chain. A new group starts its own chain. A clause after `zo` or with a queried subject in the preceding clause requires an explicit subject.

### Keep a referent accessible through a passage

`Na Vera vedi na Niko. Sal. Tara rabot.` resolves `tara` to Niko across the greeting. `Tara rabot.` after `Na Vera don na Bilet na Niko.` is rejected because the preceding frame has two non-subject entities.

`Na Vera vedi na Niko va rabot. Ela mov.` resolves `ela` to the shared subject Vera. If the clauses have different subjects, use `top` to select an explicit value from the clause or give the name again.

`Mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.` introduces an unnamed person under the label `Neri`. Later statements with `ref na Neri` constrain that same participant. A direct, positive, named existential assertion of an entity introduces the label. Introductions under negation, questions, and conditionals keep their labels inside the quantified clause. Withdrawing the introducing statement with `ret` or `kor` makes its label inaccessible in the rest of the text. [Discourse referents and scope](https://plato.stanford.edu/entries/discourse-representation-theory/)

An assertion keeps its discourse effects under `top`, `fok`, `ver`, or a reason attached with `kare`. A positive named existential in the replacement supplied by `kor` or the explanation supplied by `klar` also introduces its label. The reason attached with `kare` explains why the assertion was made, so the English preview presents the reason separately from the assertion's content.

The name marker carries information in speech. `Mi vedi sol.` means “I see the sun.” In `Mi vedi na Sol.` (“I see Sol”), the speaker sees someone or something named Sol. A shorter way to refer back can preserve that distinction at the introduction.

### Relate events and quantify over values

In `Pre ki mi parti na Severnaya-Stasion dopo tu ven na Severnaya-Stasion ku.`, I left Severnaya Stasion after you arrived there. `dopo` places the start of the departure strictly after the end of the arrival and leaves each clock time open. With repeated arrivals, qualify the intended one in the right clause, for example `tu ven na Severnaya-Stasion aro yeri at 8:30 utu+3`. A quantified time can also be reused in multiple clauses. `aft` compares the time values themselves. [Events and temporal reference](https://plato.stanford.edu/entries/discourse-representation-theory/)

Ordering is transitive for the same occurrences. In `Mi rabot dopo tu rabot va tu rabot dopo na Vera rabot.`, the two clauses can select different occurrences of your work. For example, you worked first and fourth, I worked second, and Vera worked third. Both clauses hold while `Mi rabot dopo na Vera rabot.` is false. A time anchor can distinguish occurrences at different times. [Executable countermodel](../scripts/audit-logic.py)

`Mu na Temo temp ki ref ante nau va mi mit tu aro ref ku.` says there is a time before now when I meet you. The two uses of `ref` bind to the same temporal value. `Mi ne romat tu.` and `Mi ne romat tu eni.` both deny romantic attraction at every degree. `Mi ne romat tu moder.` rules out only a moderate degree. Use a named degree when the same degree must be available to other predicates. Class declarations determine which slots can take the bound value.

### Measure what a listener recovers

The earlier `ke` question marker differed by one consonant from both `ne` and `me`. The current `kes` requires two phoneme edits to reach either root. In `Tu mov.` and `Tu morta.`, the predicate forms differ by three edits. The regression test checks `kes` and `morta` against the dictionary for single-phoneme insertions, deletions, and substitutions. Listener error rates require a listening trial.

A separate scan held word boundaries fixed and changed one phoneme at a time between dictionary roots, with at least one root in each pair being a grammar or discourse marker. Across 281 distinct fixtures at `516645e`, 22 of 659 candidates were accepted with a different tree. The five observed pairs were `da`/`na`, `da`/`ra`, `na`/`ne`, `na`/`ra`, and `me`/`ne`. For example, `Na Sol viv.` (“Sol is alive”) and `Ne sol viv.` (“The sun is not alive”) have different meanings and differ by one vowel. These counts describe the selected words and fixtures. Listener error rates depend on the recording, surrounding words, and listener.

Use the same scenarios to compare competing designs, including cases with unnamed participants, repeated events, and unknown times. Record which scenarios can preserve every intended distinction, how many syllables a speaker uses, and how often an independent listener recovers the complete meaning. Keep coverage and listener accuracy beside the length index. A design that shortens easy sentences while losing a participant, scope distinction, or event order has lost coverage.

## Reproduce the checks

```sh
cargo test --workspace
python3 scripts/audit-logic.py
cargo run --bin systean -- analyze 'Ra na Vero ki ref per imp mu na Niko ki ref per va ref na Vero mit ref na Niko ku ku.'
cargo run --bin systean -- analyze 'Mi rabot aro doman at 8:30 til 9:15 utu+3.'
cargo run --bin systean -- speak 'Mi skrib “Privet” va tu jdi mi.'
cargo run --bin systean -- analyze 'Na Vera-Petrova rabot va bibe voda.'
cargo run --bin systean -- analyze 'Mu na Temo temp ki ref ante nau va mi mit tu aro ref ku.'
printf '%s\n' 'Na Vera vedi na Niko.' 'Sal.' 'Tara rabot.' | cargo run --bin systean -- discourse
```
