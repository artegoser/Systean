mod stress;

use std::collections::BTreeSet;

use systean_core::{Language, Meaning};

const ROOTS: &str = include_str!("../../../language/corpus/roots.tsv");
const DIALOGUES: &str = include_str!("../../../language/corpus/dialogues.tsv");
const REJECTED: &str = include_str!("../../../language/corpus/rejected.tsv");
const ALPHABET: &str = include_str!("../../../language/alphabet.toml");
const LEXICON: &str = include_str!("../../../language/lexicon.toml");

fn rows(corpus: &str) -> impl Iterator<Item = &str> {
    corpus
        .lines()
        .filter(|row| !row.is_empty() && !row.starts_with('#'))
}

fn round_trip(language: &Language, text: &str) -> Meaning {
    let analysis = language
        .analyze(text)
        .unwrap_or_else(|error| panic!("{text}: {error}"));
    let written = language
        .analyze(&analysis.written)
        .unwrap_or_else(|error| panic!("{text} → {}: {error}", analysis.written));
    let spoken = language
        .analyze_spoken(&analysis.pronunciation)
        .unwrap_or_else(|error| panic!("{text} → {}: {error}", analysis.pronunciation));
    assert_eq!(analysis, written, "written form of {text}");
    assert_eq!(analysis, spoken, "spoken form of {text}");
    analysis.meaning
}

#[test]
fn original_words_have_executable_examples() {
    let language = Language::standard().unwrap();
    let mut roots = BTreeSet::new();
    for row in rows(ROOTS) {
        let (root, example) = row.split_once('\t').unwrap();
        assert!(language.words().contains_key(root), "missing root {root}");
        assert!(roots.insert(root), "duplicate fixture for {root}");
        let meaning = round_trip(&language, example);
        assert!(
            contains_root(&meaning, root),
            "{example} does not exercise {root}"
        );
    }
    assert_eq!(roots.len(), 175);
}

fn contains_root(meaning: &Meaning, expected: &str) -> bool {
    match meaning {
        Meaning::Word { root, arguments } => {
            root == expected || arguments.iter().any(|term| contains_root(term, expected))
        }
        Meaning::Name { .. } => expected == "na",
        Meaning::BoundEntity => expected == "ref",
        _ => false,
    }
}

#[test]
fn everyday_dialogues_match_english_and_round_trip() {
    let language = Language::standard().unwrap();
    for row in rows(DIALOGUES) {
        let [scene, text, english] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let analysis = language
            .analyze(text)
            .unwrap_or_else(|error| panic!("{scene} / {text}: {error}"));
        assert_eq!(analysis.english, english, "{scene} / {text}");
        round_trip(&language, text);
    }
}

#[test]
fn incomplete_or_ill_typed_sentences_are_rejected() {
    let language = Language::standard().unwrap();
    for row in rows(REJECTED) {
        let (condition, text) = row.split_once('\t').unwrap();
        assert!(language.analyze(text).is_err(), "{condition}: {text}");
    }
}

#[test]
fn changing_scope_strength_or_kind_changes_the_formal_meaning() {
    let language = Language::standard().unwrap();
    for (a, b) in [
        (
            "mi vid tu va mi viv zo tu mov",
            "mi vid tu va ki mi viv zo tu mov ku",
        ),
        ("ne ki mi vid tu va mi viv ku", "ne mi vid tu va mi viv"),
        ("ke mi vid kesi", "ke mi vid unk tu"),
        ("mi amori tu forte", "mi amori tu vasto"),
        ("mi amori tu forte", "mi romat tu forte"),
        ("ra ki ref per va ref viv ku", "ra per viv"),
    ] {
        assert_ne!(
            round_trip(&language, a),
            round_trip(&language, b),
            "{a} and {b}"
        );
    }
    assert_eq!(
        round_trip(&language, "mi vid tu"),
        round_trip(&language, "Mi vedi tu.")
    );
    assert_eq!(
        round_trip(&language, "mi ne vid tu"),
        round_trip(&language, "ne mi vid tu")
    );
    assert_eq!(
        round_trip(&language, "mi gov sit hello tis"),
        round_trip(&language, "mi gov “hello”")
    );
}

#[test]
fn combinations_keep_their_grouping_across_forms() {
    let language = Language::standard().unwrap();
    let clauses = ["mi viv", "tu mov", "mi vid tu", "na meri aud tu"];
    for left in clauses {
        for middle in clauses {
            for right in clauses {
                for conjunction in ["va", "zo", "imp"] {
                    round_trip(
                        &language,
                        &format!("{left} {conjunction} ki {middle} {conjunction} {right} ku"),
                    );
                    round_trip(
                        &language,
                        &format!("ki {left} {conjunction} {middle} ku {conjunction} {right}"),
                    );
                }
            }
        }
    }
}

#[test]
fn lexicon_is_the_source_of_spelling_and_translations() {
    let updated = LEXICON
        .replace("question_value = \"kesi\"", "question_value = \"kera\"")
        .replace("[words.na]", "[words.nami]")
        .replace("pronounced_as = \"vedi\"", "pronounced_as = \"veda\"");
    let language = Language::from_sources(ALPHABET, &updated).unwrap();
    let analysis = language.analyze("Ke nami Mari veda kera?").unwrap();
    assert_eq!(analysis.written, "Ke nami Mari veda kera?");
    assert_eq!(analysis.english, "Who or what does Mari see?");
    round_trip(&language, &analysis.written);
    assert!(language.analyze("ke na mari vid kesi").is_err());
}

#[test]
fn colliding_markers_word_forms_and_sound_mappings_fail_at_load_time() {
    let edits = [
        LEXICON.replace("question_value = \"kesi\"", "question_value = \"ku\""),
        LEXICON.replace("pronounced_as = \"audi\"", "pronounced_as = \"vedi\""),
        LEXICON.replace("[words.afek]", "[words.afek]\nmarker = \"name\""),
    ];
    for source in edits {
        assert!(Language::from_sources(ALPHABET, &source).is_err());
    }
    let broken_alphabet = ALPHABET.replace("pronunciation = \"ʐ\"", "pronunciation = \"x\"");
    assert!(Language::from_sources(&broken_alphabet, LEXICON).is_err());
}

#[test]
fn a_regular_word_needs_no_engine_changes() {
    let lexicon = format!(
        "{LEXICON}\n{}",
        r#"
[words.beki]
gloss = "welcome"
definition = "Greet an arriving guest and receive them as a guest."
result = "Proposition"
takes = ["Entity", "Entity"]
verb = "welcome"
english = "{0} {verb} {1}"
"#
    );
    let language = Language::from_sources(ALPHABET, &lexicon).unwrap();
    let analysis = language.analyze("Na Lani beki tu.").unwrap();
    assert_eq!(analysis.english, "Lani welcomes you.");
    round_trip(&language, &analysis.written);
}
