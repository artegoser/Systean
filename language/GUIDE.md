# Systean language guide

## Grammar

- A predicate normally follows its first argument. In `Mi don kniga tu.` (“I give a book to you”), `mi` is the giver, `kniga` is the item and `tu` is the recipient. Each dictionary entry gives the order of its arguments.
- A common noun can fill a participant slot directly. `Pre mi sahrani fail diskof.` means “I saved a file to a storage disk.” In `Mi ne vedi fail.` (“I do not see a file”), the negation covers the whole claim. Repeating a noun leaves open whether the two mentions refer to the same thing. Use a label to refer back to a specific participant.
- When the dictionary marks the last participant as optional, you can stop after the object. `Pre mi sahrani fail.` means “I saved a file.” The destination stays open. `Pre mi poluts pismo.` means “I received a letter.” Add the sender at the end, as in `Pre mi poluts pismo na Vera.` (“I received a letter from Vera”). A following noun always fills the available slot.
- A relationship word comes before the person it relates to. `Mama mi rabot.` means “My mother works.” `Mi vedi mama tu.` means “I see your mother.” After a subject the same word makes a claim, as in `Mi mama tu.` (“I am your mother”). In `brato mama tu` (“your mother’s brother”), each relationship takes the complete phrase to its right.
- A verb such as `desea` (“want”) can share its subject with the next action. `Mi desea zasni.` means “I want to fall asleep.” Name a different actor explicitly, as in `Mi desea tu zasni.` (“I want you to fall asleep”). After `rogata` (“ask to”), an omitted subject refers to the person being asked. `Mi rogata tu ajuta mi.` means “I ask you to help me.” A bare noun like `medik` introduces a person without identifying them. Use a name or reference to share that person across clauses.
- After `nuz`, a noun says what you need and a verb says what you need to do. Compare `Mi nuz medik.` (“I need a physician”) with `Mi nuz dokviz.` (“I need to see a doctor”). In `Mama mi nuz rabot.` (“My mother needs to work”), the same person needs and does the work. This pattern also works with `prigota` (be ready), `gotovsa` (prepare), `pozvola` (have permission), `sposen` (have the skill), `obyazan` (have a duty), `natsina` (begin) and `prodolja` (continue).
- Within a `va` chain, a verb with an omitted subject inherits the preceding clause’s subject. `Na Vera vedi na Niko va rabot.` means “Vera sees Niko and works.” Start a new group with its own subject. In `Mi bel ki tu viv ku va mi rabot.`, the `ku` closes the belief before the speaker says they work. In `Mi bel ki tu viv va rabot ku.`, both claims are part of the belief.
- `kes` introduces a question. Each `kesi` asks for the value of its typed slot. Ask for several slots of a predicate together with its time, as in `Kes kesi mit tu aro kesi?` (“Who or what meets you, and when?”). A reason introduced by `kare` leaves the question ending in `?`. `unk` describes something unknown to an explicit person. `asker` takes a grouped question as its second argument.
- Answer a yes-or-no question with `Yesa.` (“Yes”) or `Neyt.` (“No”) in the very next sentence. The answer applies to the whole claim, including `ne`. After `Kes tu ne rabot?` (“Is it false that you work?”), `Yesa.` means “I don’t work” and `Neyt.` means “I work.” A question with a slot like `Kes kesi rabot?` calls for the missing information.
- A place can follow `rabot` (work), `mit` (meet), `trenir` (exercise), `tansa` (dance) and `gulyat` (go for a walk). `Mi rabot zdes.` means “I work here.” In `Mi mit tu tamu.` (“I meet you there”), the person comes before the place.
- Ask for a place with `kesi` in a location slot. `Kes tu prisut kesi?` means “Where are you?” Use `zdes` for the speaker’s location and `tamu` for the location of a single addressee. Both places are fixed at the time of speaking. `Mi prisut zdes.` means “I am here.” `Pos mi poydi tamu.` means “I’ll go there.”
- `kare` gives the speaker's reason for an utterance, including an assertion. `Na Vera viv kare tu rabot.` asserts that Vera is alive and gives your work as the reason for saying so.
- `ne` applies to the following predicate or grouped clause. The shorter `mi ne vedi tu` has the same scope as `ne mi vedi tu`. `ki … ku` makes grouping explicit. The grammar uses the binding strengths in the lexicon and groups operators of equal strength from the left.
- `mi`, `tu`, and `nau` denote the current speaker, addressee, and utterance instant. Bare `ref` denotes the value bound by the innermost quantifier. `ra na Vero ki … ku` names the binding, and `ref na Vero` can still refer to it inside an inner quantifier. Use a class after the label to choose the value’s type, such as `per` for people, `temp` for times, or `grad` for degrees.
- Subjective words select the kind of feeling. `amori` expresses lasting attachment, `romat` romantic attraction, and `afek` affection. The qualitative degrees in order are `leto` (mild), `moder` (moderate), `forte` (strong), and `vasto` (intense). Omitting the degree leaves the strength open. `Mi amori tu.` says I feel a lasting attachment to you. `Mi amori tu moder.` says the attachment is moderate. An explicit degree applies to the closest predicate that can take it. To give a degree to an outer predicate, close the inner one with `ki … ku` first. Numeric degrees from zero to one use a separate scale.
- Use `eni` to make the open degree explicit. Zero is the lower endpoint of the numeric degree scale. Both `Mi ne amori tu.` and `Mi ne amori tu eni.` deny lasting attachment at every degree. `Kes tu romat mi eni?` asks whether you feel romantic attraction to me at any intensity.

## Describing a noun

Put properties before the noun and its owner after it. `Mi vedi vet jeltara domo.` means “I see an old yellow house.” In `Mi vedi vet kapa tu.` (“I see your old hat”), `vet` describes the hat and `tu` says whose it is. A relative property such as `vet` uses the speaker’s judgment here. Use a full predicate to specify another judge.

Owners can include a relationship. `Mi vedi kniga mama mi.` means “I see my mother’s book.” An open participant slot takes priority over an owner. In `Mi don kniga tu.` (“I give a book to you”), `tu` is the recipient. Group the noun and its owner together to keep them in one slot, as in `Mi don ki kniga mi ku tu.` (“I give my book to you”).

## Who is included?

| Word | People included | Example |
| --- | --- | --- |
| `mi` | Speaker | `Mi rabot.` I work. |
| `tu` | One person addressed | `Tu rabot.` You work. |
| `tumi` | Speaker and the one person addressed | `Tumi rabot.` You and I work. |
| `tuves` | Everyone addressed, at least two people | `Tuves rabot.` All of you work. |
| `vami` | Everyone taking part in this conversation | `Vami rabot.` We work. |
| `miven` | The participants left after excluding everyone addressed, at least two people including the speaker | `Miven rabot.` The rest of us work. |

If three friends are talking and you turn to one of them, `tumi` includes you and that friend. `miven` includes you and the third friend. `vami` includes all three. People who merely overhear the conversation do not count as participants.

Keep the same word after a verb or a relationship word. `Na Vera vedi tumi.` means “Vera sees you and me.” `Mama tumi` means the mother you and I share. `Tumi vedi tumi.` means “You and I see ourselves.”

## Time

| Systean | English |
| --- | --- |
| `Pre mi mit tu.` | I met you. |
| `Pos mi mit tu.` | I will meet you. |
| `Pre ki mi parti na Severnaya-Stasion dopo tu ven na Severnaya-Stasion ku.` | I left Severnaya Stasion after you arrived at Severnaya Stasion. |
| `Mi rabot aro iuno.` | In June, I work. |
| `Pre mi mit tu aro meserna iulio vespera.` | One evening in early July, I met you. |
| `Mi mit tu aro nau.` | I meet you now. |
| `Mi rabot aro previk.` | I worked last week. |
| `Kes tu mit mi aro domutro?` | Will you meet me tomorrow morning? |
| `Pos mi rabot aro odiven.` | I will work this evening. |
| `Mi mit tu aro doman at 8:30.` | I will meet you tomorrow at 8:30. |
| `Mi mit tu aro doman at 8:30 utu+3.` | I will meet you tomorrow at 8:30 UTC+3. |
| `Mi rabot aro doman at 8:30 til 9:15 utu+3.` | I will work tomorrow sometime between 8:30 and 9:15 UTC+3. |
| `Na Vera mit na Niko aro 29 fevral 2028 at 8:30 utu.` | Vera meets Niko at 08:30 UTC on February 29, 2028. |

Use `pre` or `pos` when the only time you want to give is past or future. `aro` says the clause holds at some instant within the stated time. The tense and stated time must agree. `A dopo B` says the start of A is strictly later than the end of B. Give one affirmative occurrence on each side. A start or finish clause can name a boundary explicitly. A tense or time anchor on the whole comparison applies to A. B must finish before A starts. An unmarked clause leaves its time open.

After `aro`, give a month, a time of day, or both in that order. Put `meserna` before a month to select its first third. A time of day can be `matina` (morning), `tardesa` (afternoon), `vespera` (evening) or `noktara` (night). The day and year remain open.

The same month names work in dates and after a time. `Nau iuno.` means “It is June now” and `Nau iulio.` means “It is July now.” In `Mi rabot aro 2 iulio 2019.`, the day and year identify a particular July date.

The relative days are `preyeri`, `yeri`, `odi`, `doman`, and `posdoman`, from two days ago through two days from now. `di` followed by a signed count extends the same calendar convention, as in `di -3` and `di +4`. Calendar days and clock times use the speaker’s local time unless the speaker specifies an offset. With an explicit offset, the relative day is reckoned in that zone.

| Calendar period | Last | This | Next |
| --- | --- | --- | --- |
| Week | `previk` | `nauvik` | `posvik` |
| Weekend | `prevend` | `nauvend` | `posvend` |
| Month | `premes` | `naumes` | `posmes` |
| Quarter | `prekvart` | `naukvart` | `poskvart` |
| Year | `pregod` | `naugod` | `posgod` |

Weeks begin on Monday. `nauvend` means the Saturday and Sunday of the week containing today. On Sunday, `posvend` points to the following weekend. Use `pre` or `pos` to locate an event within a period that could fall on either side of the present moment.

| Local time | Yesterday | Today | Tomorrow |
| --- | --- | --- | --- |
| Morning, 06:00 to noon | `yerutro` | `odutro` | `domutro` |
| Afternoon, noon to 18:00 | `yeraft` | `odaft` | `domaft` |
| Evening, 18:00 to 22:00 | `yeriven` | `odiven` | `domiven` |

Each period includes its start and excludes its end. A night runs from 22:00 to 06:00 the following day. `yernayt` (“last night”) is the most recent night that has ended. `odnayt` (“tonight”) starts at 22:00 today, and `domnayt` (“tomorrow night”) starts at 22:00 tomorrow.

Write absolute dates as day, month name, and four-digit year. Use 24-hour time after `at`. To specify an offset, use `utu` for UTC or an offset such as `utu+3` or `utu-5:30`. An absolute date and time with an explicit offset normalize to UTC. `til` gives the exclusive end of a window. A clock alone after `til` uses the start date. Give the end date explicitly when the window crosses midnight, as in `odi at 23:00 til doman at 1:00`. An endpoint given as a date starts at midnight. A clock reading without an offset denotes the matching local time or times, including both occurrences during a clock change. A slot that requires one instant takes `nau` or a clock reading with an explicit offset.

## Measurements

Give a sum directly where a sentence calls for money. `Mi vosa 2 euro tu.` means “I owe you 2 euros.” In `Bilet kosta 2 euro.` (“A ticket costs 2 euros”), the price already has separate slots for the number and the currency.

Put the number before its unit. Use `ki … ku` to group the measurement inside a sentence. In `Konserta durata ki 2 hor ku.` (“A concert lasts for 2 hours”), the unit must measure time. For a comparison like `Ki 30 minuta ku dimidia ki 1 hor ku.` (“30 minutes equal half an hour”), both sides must measure the same kind of quantity. Compare temperatures on the Kelvin scale and monetary amounts in the same currency. The parser checks unit compatibility. It does not evaluate the arithmetic.

## Spelling names

Write a name after `na` using the regular sounds of the alphabet. In `Na Alyona-Ivanovna`, the `y` is the glide /j/ in English *yes*. The letter `j` makes the sound /ʐ/ instead. Systean keeps its usual first-syllable stress.

Exact English keeps the spelling of each name part. Natural English renders /j/ as `y`, /ʐ/ as `zh` and /x/ as `kh`. For example, `Na Jora` becomes “Zhora”. These spellings approximate pronunciation. They cannot recover the original spelling in another language. Quoted text and reference labels keep their spelling.

## References across sentences

`Na Vera vedi na Niko. Sal. Tara rabot.` means “Vera sees Niko. Hello. Niko works.” Use `tara` when the clause names exactly one entity after the subject and that entity has a name or label. In `Pre mi poluts jaloba na Vera.` (“I received a written complaint from Vera”), both the complaint and Vera count. To say “I called Vera,” repeat her name in `Pre mi zvonit na Vera.`

`ela` refers to the preceding sentence’s named subject, including a subject shared by every clause in a `va` chain. In `Na Vera vedi na Niko va rabot. Ela mov.`, Vera moves. Bare interjections such as `Sal.` preserve these targets.

Use `top` to choose an explicit topic and `fok` to mark focus. The selected value must also appear in the clause. `Na Niko top na Vera vedi na Niko. Ela rabot.` sets Niko as the topic, so the second sentence means “Niko works.”

Use a discourse label for a participant you want to refer to throughout a text. `Mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.` means “Someone sees me. That person works.” Only an entity introduced by a top-level named existential assertion gets a discourse label. Each label can be introduced once per text.

Each use of `vak`, `hid`, or `unk` leaves its argument's identity open independently, including under negation. Use a bound reference when two slots must share a value.

The Workbench accepts full text separated by sentence punctuation or spoken `du`. The `discourse` CLI reads one expression per line. `ret`, `kor`, and `klar` require a statement immediately before them. If `ret` withdraws a statement or `kor` replaces it, any label introduced by that statement leaves scope.

## Writing and speech

Capitalization and commas help readers. The grammar takes its question, scope, and reference cues from words. Written quotation marks correspond to spoken `sit … tis`. Plain quoted words can be pronounced directly. `kapi` marks a quote that starts with a capital letter. `liter` encodes exact text as consonant–vowel groups, one group of syllables per Unicode character. Written name parts use hyphens, and spoken name parts use `noma`.

Pronunciation is defined over sequences of phonemes with audible word boundaries. Spaces in the phoneme transcription represent those boundaries. A token can be pronounced as one continuous word, and speakers keep a boundary audible wherever two words would otherwise merge. Lexical stress falls on the first syllable, marked with `ˈ` on words of more than one syllable. The engine requires both canonical forms of an accepted expression to recover its original tree. Whether near-sounding forms remain easy to distinguish at conversational speed is a separate listening question.

Use `kes` to ask a question and `morta` to say someone dies. Each is at least two phoneme edits from every other dictionary root. Older written text can use `ke` and `mor` as aliases. Spoken input uses the full forms.

The expressiveness audit gives the Boolean proof and the first-order construction, examines structural limits, and compares real examples in writing, speech, and English. [Expressiveness audit](EXPRESSIVENESS.md)

## Add a word

The key in `[words]` is the word's spelling. The alphabet supplies one sound for each letter. The lexicon records the word's definition, argument types, and English template. [Lexicon](lexicon.toml) · [Alphabet](alphabet.toml)

Prioritize concepts used in ordinary conversation. Use English and Russian frequency lists to identify candidates, then compare how other languages divide their senses. For example, English *letter* can mean a written message (`pismo`) or a member of an alphabet (`bukva`). Give each sense its own root, definition, and English rendering. [Oxford 3000](https://www.oxfordlearnersdictionaries.com/about/oxford3000) · [Russian corpus frequencies](https://ssharoff.github.io/frqc/) · [Intercontinental Dictionary Series](https://concepticon.clld.org/contributions/Key-2016-1310)

Each word starts with a short `gloss` and a full `definition`. Its `grammar` table specifies how the word works in Systean. The English wording is grouped by use.

| Table | Contents |
| --- | --- |
| `english.general` | Forms shared by both styles, such as a plural or the form before a noun |
| `english.exact` | The required translation, including the verb and irregular past where needed |
| `english.natural` | An optional alternative for reading |

For example, `lohman` means “in tatters” as a predicate and “tattered” before a noun. The grammar allows the second position, and the shared English form supplies its wording.

```toml
[words.lohman]
gloss = "tattered (fabric)"
definition = "The fabric of the item is torn in many places, leaving loose strips along the tears."
grammar = { result = "Proposition", takes = ["Entity"], descriptive = true }
english.general = { modifier = "tattered" }
english.exact = { verb = "be", template = "{0} {verb} in tatters" }
```

A predicate can supply a shorter reading with `english.natural = { verb = "fear", template = "{0} {verb} {1}" }`. When `english.natural` is absent, both styles use `english.exact`. Both English templates must cover the same required participants. The natural style can also leave the speaker’s judgment implicit, use “a” for an existential subject and use a personal pronoun after an explicit class statement.

A regular verb uses `grammar.takes` for the argument types in sentence order. For example, `grammar.takes = ["Entity", "Intensity"]` asks for an entity before the predicate. The degree follows the predicate and uses the lexicon’s `default_intensity` when omitted. The definition explains what each participant does. In an English template, `{0}` is the first argument, `{1}` is the second, and `{verb}` is the inflected English verb.

For verbs followed by an action, `grammar.infinitive = "subject"` lets the action inherit the subject (“I tried to leave”). With `object`, it inherits the first object (“I asked you to leave”). Use `independent` for verbs like “want” that allow both “I want to leave” and “I want you to leave.” With `explicit`, the action always names its own subject (“The rule requires you to leave”). Supply the full clause in `english.exact.template` for cases where the shorter form would lose information.

Use `grammar.optional_last = true` on a three-part action when the final participant can be left unstated. The English template must end with the preposition and `{2}`, as in `{0} {verb} {1} from {2}`. For an action with only a subject and an optional place, mark `grammar.place_slot = 1` and end the template with `at {1}`. The short form can end before a clause connector or closing group, or at the end of the sentence.

For a verb that takes either a noun or its own subject’s action, keep both `Entity` slots and set `grammar.action_link = true`. The English template covers the noun. The link supplies the words between the inflected verb and the action, as in `english.general.action_link = "ready to"` for “I am ready to go home.”

For a noun like `mama` (“mother”), `english.general.subject_possessive = "her"` gives “My mother shook her head” for `Pre mama mi hedvey.` Use `"his"` or `"her"` only when the noun itself conveys that information. Names and other singular nouns default to “their” in this construction.

Mark a class predicate with `grammar.class = true`. A class with one slot can restrict a quantifier. A class that takes one `Entity` can also stand alone as a common noun. For a relationship, give two `Entity` slots and a template such as `{0} {verb} a sister of {1}`. When used as a noun, the word takes the second participant explicitly. Give the English singular in the template and its plural in `english.general.plural`. If English normally drops the article for an uncounted use, supply `english.general.bare`, as in “I ate soup” and “two servings of soup.” When the uncounted English form takes a plural verb, add `english.general.bare_plural = true`. Compare “French fries are freshly prepared” with “One serving of French fries is freshly prepared.”

English “have” covers several relationships. `Mi hab velo.` means “I have a bicycle.” `Mi imetra velo.` says “I own a bicycle.” Both take a `Possession`, which accepts ordinary nouns and excludes health conditions. Use `Mi boleyu prostuda.` for “I have a cold.” The distinction stays in force when a reference stands for the noun.

For a location in an English template such as `{0} {verb} to {1}`, set `grammar.place_slot = 1`. The number identifies the destination or site after “to” or “at”. A place word can supply a `english.general.locative` such as “here” for that slot. Its ordinary English wording still applies elsewhere, as in `Mi smotri zdes.` (“I look at this place”).

Use `grammar.roles` on a noun to say which specialized slots it can fill. For example, `fail` can name digital content or serve as storage, `diskof` names storage, and `dengi` names money. A verb can select `Food` or `Liquid` according to its meaning. Soup can fill either slot. The same check applies to a subject, as in `Voda tekuva.` (“Water is flowing”). A `WrittenWork` can be read or proofread. The second argument of `boleyu` takes a `HealthCondition`. Use `lekami` with a `Medication` as in `Pre mi lekami pilula.` (“I took a pill”). The other roles are `DigitalContent`, `Storage`, `Money`, `FinancialAccount`, and `Currency`. A predicate lists the required roles in `grammar.takes`. The same nouns can still fill ordinary `Entity` slots. A label introduced with a noun keeps that noun’s roles. A proper name alone leaves them open.

For a unit with `grammar.result = "Measure"`, give its `grammar.dimension`, such as `"duration"` or `"length"`. Give a predicate the same `grammar.dimension` to require that kind of measurement in its measure slots. Use `grammar.same_dimension = true` when the measurements must be compatible with one another and the predicate accepts more than one dimension.

If a number or count takes a noun in English, give its singular and plural forms in `english.general.count_noun`, as in `["seat", "seats"]`. The numeric placeholder then includes the noun. For a price, the `Currency` argument supplies the unit for the amount. A currency word provides the two forms in `english.general.currency_unit`, as in `["euro", "euros"]`.

Set `grammar.occurrence = true` on a proposition predicate that describes one occurrence with a start and an end. This lets its clause fill an operand of `dopo`.

```toml
[words.mit]
gloss = "meet"
definition = "Two people come together in person. If a location follows the second person, it specifies where they meet."
grammar = { result = "Proposition", takes = ["Entity", "Entity", "Entity"], optional_last = true, place_slot = 2, occurrence = true }
english.exact = { verb = "meet", template = "{0} {verb} {1} at {2}" }
```

Give every word a review example in [`language/corpus/roots.tsv`](corpus/roots.tsv). Use several sentences when a word needs a prior reference. The tests reparse the written and spoken forms. [Dialogue examples](corpus/dialogues.tsv) also check the expected English translation. [`language/corpus/rejected.tsv`](corpus/rejected.tsv) covers incomplete expressions and invalid constructions.

## Review the dictionary

Run the interactive reviewer from the repository root with Python 3.11 or later on Linux or macOS.

```sh
python3 scripts/review-lexicon.py
python3 scripts/review-lexicon.py --from sol
```

The reviewer shows one entry at a time in lexicon order. Press Enter to approve and advance, `v` to see the example’s pronunciation and English, or `e` to edit the entry in `$VISUAL` or `$EDITOR`. You can also type `v` followed by your own Systean expression. The engine validates edits before they are saved to the lexicon. If you rename a word, update any examples or documentation that use its old spelling.

Use `n` to skip, `p` to go back, `g ROOT` to jump, and `q` to quit. Review progress is local. When reopened, the reviewer starts at the first new, changed, or unapproved entry.

## Verify changes

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run --bin systean -- check
cd site
pnpm check
pnpm build
```
