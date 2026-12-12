# Systean

**A constructed language for writing and speaking with precise meaning.**

Systean gives each letter a fixed sound and each word a defined sense. The grammar makes clear who does what, which part of a sentence a word applies to, and how to refer back to someone already mentioned. The same grammar works in writing and speech.

[Learn Systean](https://systean.vercel.app/learn) · [Browse the dictionary](https://systean.vercel.app/dictionary) · [Open the Workbench](https://systean.vercel.app/analyzer)

## Your first sentences

| Systean | English |
| --- | --- |
| `Mi vedi tu.` | I see you. |
| `Mi ne vedi tu.` | I do not see you. |
| `Kes tu vedi mi?` | Do you see me? |

`mi` is the speaker and `tu` is the addressee. `vedi` takes the person who sees first and the person or thing they see second. `ne` negates the predicate, and `kes` turns a statement into a question.

## Everyday phrases

| Systean | English |
| --- | --- |
| `Mama mi rabot.` | My mother works. |
| `Mama mi rabot bolnitsa.` | My mother works at a hospital. |
| `Mi nuz sahrani fail.` | I need to save a file. |
| `Pre mi sahrani fail diskof.` | I saved a file to a storage disk. |

Put the relationship first in `mama mi` (“my mother”). Swap `mi` for `tu` to say “your mother.” Common nouns such as `fail` (“file”) need no article. The dictionary shows which details you can leave out, such as where you work or where you saved a file.

## What the language specifies

- **Roles.** `Mi don kniga tu.` (“I give a book to you”) puts the giver, the thing given, and the recipient in a fixed order.
- **Scope.** `ki … ku` groups a clause so you can choose exactly what a negation, condition, or other operator applies to.
- **References.** `na` introduces a name. You can label a person or thing and refer to it in a later sentence.
- **Time and degree.** You can give a calendar date, a time window with a UTC offset, or an explicit degree of a feeling.

Systean is in active development. The browser Workbench and terminal use the same Rust engine. They show an expression’s grammatical structure, English rendering, and pronunciation, and check that its canonical written and spoken forms recover the same structure.

## Try it locally

Run the analyzer from the repository root with Rust installed.

```sh
cargo run --bin systean -- analyze 'Kes tu vedi mi?'
```

### Translate a file into English

```sh
cargo run --quiet -- translate examples/crime-and-punishment-1.md
cargo run --quiet -- translate examples/crime-and-punishment-1.md -o chapter.en.md
```

The first command prints the English translation of the [Systean reading example](examples/crime-and-punishment-1.md). The second saves it as `chapter.en.md`.

`translate` defaults to `--style natural` for reading. Add `--style exact` to keep explicit names, judgments and quantifiers. For a single expression, `english` defaults to `exact` and also accepts `--style natural`.

| Systean | Exact | Natural |
| --- | --- | --- |
| `Mi timor tu.` | I feel fear of you. | I fear you. |
| `Na Vera moloden mi.` | Vera is young according to me. | Vera is young. |

Both styles use the same analysis. Use `analyze` or `analyze-text` to inspect the formal meaning. English can introduce ambiguities of its own.

Use UTF-8 text with one or more complete sentences per line. References carry across lines. Use `-` as the input path to read from a pipe. The command checks the whole document before writing and leaves existing output files untouched.

Blank lines, dialogue dashes (`— `), and italics around a whole line (`*…*`) stay in place. Lines starting with `#` or `>` and lines containing only `---` pass through unchanged, so you can include headings and notes.

The built-in file translator also reads the [historical vocabulary](language/supplements/history.toml). The everyday dictionary and single-expression commands use the core lexicon. With `--language DIRECTORY`, the CLI uses only the vocabulary in that directory’s `lexicon.toml`.

For the browser lessons, dictionary, and Workbench, see the [site setup](site/README.md).

## Explore the language

- [Language guide](language/GUIDE.md) for grammar, time, references, and pronunciation.
- [Lexicon](language/lexicon.toml) and [alphabet](language/alphabet.toml) for the words and sounds.
- [Dictionary reviewer](language/GUIDE.md#review-the-dictionary) to check examples, read pronunciations, and edit entries one at a time.
- [Expressiveness audit](language/EXPRESSIVENESS.md) for the design and its limits.
- [Contributing a word](language/GUIDE.md#add-a-word) for dictionary entries and verification.

[MIT License](LICENSE)
