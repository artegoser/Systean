mod stress;

use std::collections::{BTreeMap, BTreeSet};

use systean_core::{EnglishStyle, Inspection, Language, Meaning};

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

fn document_round_trip(language: &Language, source: &str) -> (Vec<Inspection>, Vec<Inspection>) {
    let written = language
        .inspect_text(source, false)
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let phonemes = written
        .iter()
        .map(|part| part.analysis.pronunciation.as_str())
        .collect::<Vec<_>>()
        .join(" du ");
    let spoken = language
        .inspect_text(&phonemes, true)
        .unwrap_or_else(|error| panic!("{source} → {phonemes}: {error}"));
    let canonical = written
        .iter()
        .map(|part| {
            let text = &part.analysis.written;
            if written.len() == 1 || text.ends_with(['.', '?', '!']) {
                text.clone()
            } else {
                format!("{text}.")
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let reparsed = language
        .inspect_text(&canonical, false)
        .unwrap_or_else(|error| panic!("{source} → {canonical}: {error}"));
    for recovered in [&spoken, &reparsed] {
        assert!(
            written
                .iter()
                .map(|part| &part.analysis)
                .eq(recovered.iter().map(|part| &part.analysis)),
            "{source}"
        );
    }
    (written, spoken)
}

#[test]
fn dictionary_entries_have_distinct_glosses_and_definitions() {
    let language = Language::for_reading().unwrap();
    let mut seen = BTreeMap::new();
    for (root, word) in language.words() {
        for (field, text) in [("gloss", &word.gloss), ("definition", &word.definition)] {
            let key = text
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            assert!(!key.is_empty(), "empty {field} for {root}");
            if let Some(other) = seen.insert((field, key), root) {
                panic!("{root} and {other} share the same {field}: {text}");
            }
        }
    }
}

#[test]
fn reading_vocabulary_is_separate_and_round_trips() {
    let core = Language::standard().unwrap();
    let reading = Language::for_reading().unwrap();
    let mut extra = BTreeSet::new();
    for row in rows(include_str!("../../../language/supplements/history.tsv")) {
        let (root, example) = row.split_once('\t').unwrap();
        assert!(extra.insert(root));
        assert!(!core.words().contains_key(root));
        let (parts, _) = document_round_trip(&reading, example);
        assert!(
            parts
                .iter()
                .any(|part| contains_root(&part.analysis.meaning, root))
        );
    }
    assert_eq!(core.words().len() + extra.len(), reading.words().len());
}

#[test]
fn reading_example_round_trips_as_one_document() {
    let language = Language::for_reading().unwrap();
    let (_, body) = include_str!("../../../examples/crime-and-punishment-1.md")
        .split_once("\n---\n")
        .unwrap();
    let source = body
        .lines()
        .map(|line| line.trim_start_matches("— ").trim_matches('*'))
        .collect::<Vec<_>>()
        .join(" ");
    let (parts, _) = document_round_trip(&language, &source);
    assert!(
        parts
            .iter()
            .any(|part| part.analysis.english == "1.15 imperial rubles remain.")
    );
}

#[test]
fn root_examples_use_their_word_in_both_forms() {
    let language = Language::standard().unwrap();
    let mut roots = BTreeSet::new();
    for row in rows(ROOTS) {
        let (root, example) = row.split_once('\t').unwrap();
        assert!(language.words().contains_key(root), "missing root {root}");
        assert!(roots.insert(root), "duplicate fixture for {root}");
        let (inspections, _) = document_round_trip(&language, example);
        let mut natural = language
            .discourse()
            .with_english_style(EnglishStyle::Natural);
        for part in &inspections {
            let analysis = natural.analyze(&part.analysis.written).unwrap();
            assert_eq!(analysis.meaning, part.analysis.meaning, "{root}");
            assert!(!analysis.english.trim().is_empty(), "{root}");
        }
        assert!(
            inspections.iter().any(|part| {
                contains_root(&part.analysis.meaning, root)
                    || language.words()[root].grammar.day_offset.is_some()
                        && part
                            .words
                            .iter()
                            .any(|word| word.root.as_deref() == Some(root))
            }),
            "{example} does not exercise {root}"
        );
    }
    for root in language.words().keys() {
        assert!(
            roots.contains(root.as_str()),
            "missing review example for {root}"
        );
    }
}

fn contains_root(meaning: &Meaning, expected: &str) -> bool {
    match meaning {
        Meaning::Word { root, arguments }
        | Meaning::ClassEntity {
            root, arguments, ..
        } => root == expected || arguments.iter().any(|term| contains_root(term, expected)),
        Meaning::Name { .. } => expected == "na",
        Meaning::BoundEntity
        | Meaning::BoundReference { .. }
        | Meaning::BoundValue { .. }
        | Meaning::DiscourseReference { .. } => expected == "ref",
        Meaning::Binding {
            restriction, body, ..
        } => restriction.as_deref() == Some(expected) || contains_root(body, expected),
        _ => false,
    }
}

#[test]
fn everyday_dialogues_match_english_and_round_trip() {
    let language = Language::standard().unwrap();
    for row in rows(DIALOGUES) {
        let [scene, text, english] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let (inspections, _) = document_round_trip(&language, text);
        let translation = inspections
            .iter()
            .map(|part| part.analysis.english.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(translation, english, "{scene} / {text}");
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
fn measurement_constraints_follow_the_unit_across_forms() {
    let language = Language::standard().unwrap();
    for source in [
        "Ki 30 minuta ku dimidia ki 1 hor ku.",
        "Ki 500 gram ku dimidia ki 1 kilogram ku.",
        "Ki 1 metr ku dimidia ki 200 santimetr ku.",
        "Voda temperat ki 5 selsia ku.",
        "Konserta durata ki 2 h ku.",
        "Kes konserta durata kesi?",
        "Konserta durata vak.",
        "Pre mi prognoza distansa ki 3 milia ku.",
    ] {
        round_trip(&language, source);
    }
    let error = language.analyze("Konserta durata ki 2 m ku.").unwrap_err();
    assert!(error.detail().contains("duration") && error.detail().contains("length"));
    let renamed = LEXICON.replace("[words.durata]", "[words.lasta]");
    let renamed = Language::from_sources(ALPHABET, &renamed).unwrap();
    round_trip(&renamed, "Konserta lasta ki 2 hor ku.");
    assert!(renamed.analyze("Konserta lasta ki 2 metr ku.").is_err());
}

#[test]
fn entity_roles_follow_nouns_and_explicit_references() {
    let language = Language::standard().unwrap();
    for source in [
        "Pre mi sahrani fail diskof.",
        "Mi bibe supat.",
        "Mi edi supat.",
        "Mu na Karo supat ki mi vedi ref ku. Mi edi ref na Karo.",
        "Mu na Dara pilula ki mi vedi ref ku. Pre mi lekami ref na Dara.",
        "Mu na Dara prostuda ki mi boleyu ref ku.",
        "Mu na Dara pilula ki mi hab ref ku. Mi hab ref na Dara.",
        "Mu na Dara supat ki mi vedi ref ku. Ref na Dara tekuva.",
        "Mu jidkost tekuva.",
        "Voda tekuva va kapati.",
        "Pre mi sahrani foto fail.",
        "Pre mi sahrani dokuma na Nord.",
        "Pre mi sahrani vak diskof.",
        "Mu na Dara diskof ki mi sahrani fail ref ku.",
        "Mu na Dara diskof ki mi vedi ref ku. Pre mi sahrani fail ref na Dara.",
        "Mu na Dara diskof ki mi vedi ref ku. Ref na Dara in domo. Pre mi sahrani fail ela.",
    ] {
        document_round_trip(&language, source);
    }
    let error = language
        .inspect_text(
            "Mu na Dara kniga ki mi vedi ref ku. Pre mi sahrani fail ref na Dara.",
            false,
        )
        .unwrap_err();
    assert!(error.detail().contains("storage") && error.detail().contains("kniga"));
    let error = language
        .inspect_text(
            "Mu na Dara kniga ki mi vedi ref ku. Ref na Dara tekuva.",
            false,
        )
        .unwrap_err();
    assert!(error.detail().contains("liquid") && error.detail().contains("kniga"));
    let error = language
        .inspect_text(
            "Mu na Dara prostuda ki mi boleyu ref ku. Mi hab ref na Dara.",
            false,
        )
        .unwrap_err();
    assert!(error.detail().contains("possession") && error.detail().contains("prostuda"));
    let renamed = LEXICON
        .replace("[words.sahrani]", "[words.salvari]")
        .replace("[words.diskof]", "[words.diskum]");
    let renamed = Language::from_sources(ALPHABET, &renamed).unwrap();
    round_trip(&renamed, "Pre mi salvari fail diskum.");
    assert!(renamed.analyze("Pre mi salvari dengi diskum.").is_err());
}

#[test]
fn group_pronouns_keep_number_and_case_across_clauses() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Na Vera vedi tumi.", "Vera sees you and me."),
        ("Tumi kompan na Vera.", "You and I are Vera's friends."),
        ("Kes tumi sestra kesi?", "Whose sisters are you and I?"),
        ("Kes tuves vedi tuves?", "Do all of you see yourselves?"),
        ("Pre tuves jenat.", "All of you were married."),
        ("Da tuves umiva!", "All of you, wash your faces!"),
        (
            "Me tuves jdi mi aro doman.",
            "All of you, please wait for me tomorrow.",
        ),
        (
            "Mi rogata tuves ajuta miven.",
            "I ask all of you to help the rest of us.",
        ),
        ("Vami desea vami nastav.", "We want to be teachers."),
        ("Vami ne saspi.", "We are not asleep."),
        (
            "Vami umiva va grumira.",
            "We wash our faces and comb our hair.",
        ),
        ("Pre mama mi hedvey.", "My mother shook her head."),
        ("Otets tu nuz umiva.", "Your father needs to wash his face."),
        ("Pre na Vera hedvey.", "Vera shook their head."),
        ("Pre medik hedvey.", "A physician shook their head."),
        ("Rov 1 jensina hedvey.", "Exactly 1 woman shakes her head."),
        (
            "Rov 2 jensina hedvey.",
            "Exactly 2 women shake their heads.",
        ),
        ("Rov 2 per umiva.", "Exactly 2 people wash their faces."),
        ("Vami vedi vami.", "We see ourselves."),
        ("Vami rabot aro doman.", "We will work tomorrow."),
        ("Miven jdi tu.", "The rest of us wait for you."),
    ] {
        round_trip(&language, source);
        assert_eq!(
            language.analyze(source).unwrap().english,
            expected,
            "{source}"
        );
    }
    let renamed = LEXICON.replace("[words.tumi]", "[words.testduo]");
    let renamed = Language::from_sources(ALPHABET, &renamed).unwrap();
    assert_eq!(
        renamed
            .analyze("Mama testduo ajuta testduo.")
            .unwrap()
            .english,
        "Our mother helps you and me."
    );
}

#[test]
fn relationships_name_a_participant_without_changing_the_predicate() {
    let language = Language::standard().unwrap();
    for (source, english) in [
        ("mama mi", "my mother"),
        ("Mi mama tu.", "I am your mother."),
        ("Mama mi patsient.", "My mother is a patient."),
        ("Mi mama patsient.", "I am a patient's mother."),
        ("Mi vedi brato mama tu.", "I see your mother's brother."),
        (
            "Mi vedi kompan ki na Vera grup na Niko ku.",
            "I see a friend of the group consisting of Vera and Niko.",
        ),
        (
            "Rov 2 per kompan ki na Vera grup na Niko ku.",
            "Exactly 2 people are friends of the group consisting of Vera and Niko.",
        ),
        ("Mi ne vedi mama tu.", "I do not see your mother."),
        ("Mama mi ne rabot.", "My mother does not work."),
        ("Mi rabot va mama mi rabot.", "I work and my mother works."),
        ("Mi rabot va mama tu.", "I work and am your mother."),
        (
            "Mi rabot va patsient vedi mi.",
            "I work and a patient sees me.",
        ),
        ("Kes mama kesi rabot?", "Whose mother works?"),
        ("Kes tu vedi mama kesi?", "Whose mother do you see?"),
        ("Kes tu mama kesi?", "Whose mother are you?"),
        ("Kes kesi mama tu?", "Who is your mother?"),
        ("Rov 2 per sestra tu.", "Exactly 2 people are your sisters."),
    ] {
        let (inspected, _) = document_round_trip(&language, source);
        assert_eq!(inspected[0].analysis.english, english, "{source}");
    }
    let (parts, _) = document_round_trip(&language, "Mi vedi mama tu.");
    assert_eq!(parts[0].words[2].operands, Some(vec![vec![3]]));
    for source in [
        "Na Vera rabot. Mi vedi mama ela.",
        "Mu na Vera per ki mi vedi mama ref ku. Mi vedi sestra ref na Vera.",
        "Mi vedi mama tu va mi ne vedi mama mi.",
    ] {
        document_round_trip(&language, source);
    }
    for source in [
        "Mi vedi mama.",
        "Mi vedi mi mama.",
        "Mi vedi mama 3.",
        "Mi sahrani fail mama tu.",
        "Mi vedi mama tu va mi ne vedi mama tu.",
        "Mi vedi mama ref na Vera.",
        "Na Vera rabot. Mi vedi mama ela va mi ne vedi mama na Vera.",
    ] {
        assert!(language.inspect_text(source, false).is_err(), "{source}");
    }
}

#[test]
fn noun_descriptions_preserve_owners_roles_and_scope() {
    let language = Language::standard().unwrap();
    for (source, english) in [
        ("Mi nuz nov kniga.", "I need a new book."),
        ("Kniga ki mama mi ku gryaz.", "My mother's book is dirty."),
        (
            "Mi don ki kniga mama mi ku tu.",
            "I give my mother's book to you.",
        ),
        ("Mi sahrani ki nov fail mi ku.", "I save my new file."),
        ("Mi ne vedi vet kapa tu.", "I do not see your old hat."),
        ("Mi vedi moloden mujin.", "I see a young man."),
        ("Kapa mi pognut.", "My hat is bent out of shape."),
        (
            "Na Vera rabot. Mi vedi vet kapa ela.",
            "I see Vera's old hat.",
        ),
    ] {
        let (parts, _) = document_round_trip(&language, source);
        assert_eq!(parts.last().unwrap().analysis.english, english, "{source}");
    }
    let (parts, _) = document_round_trip(&language, "Mi vedi vet kapa tu.");
    let modifier = &parts[0].words[2];
    assert_eq!(modifier.root.as_deref(), Some("vet"));
    assert!(!modifier.english.is_empty());
    assert_ne!(
        round_trip(&language, "Mi vedi vet kapa."),
        round_trip(&language, "Mi vedi nov kapa.")
    );
    assert!(
        language
            .analyze("Mi vedi vet kapa va mi ne vedi nov kapa.")
            .is_ok()
    );
    assert!(
        language
            .analyze("Mi vedi vet kapa va mi ne vedi vet kapa.")
            .is_err()
    );
}

#[test]
fn common_nouns_fill_argument_slots_without_names() {
    let language = Language::standard().unwrap();
    for (source, english) in [
        ("fail", "a file"),
        (
            "Pre mi sahrani fail diskof.",
            "I saved a file to a storage disk.",
        ),
        (
            "Pre mi erseta dengi viyaja.",
            "I set money aside for a trip.",
        ),
        ("Fail ne in diskof.", "No file is inside any storage disk."),
        ("Mi ne vedi fail.", "I do not see a file."),
        ("Mi ne boleyu prostuda.", "I do not have a cold."),
        ("Na Fail in diskof.", "Fail is inside a storage disk."),
        (
            "Kes tu sahrani kesi diskof?",
            "What data do you save to a storage disk?",
        ),
        (
            "Mi bel ki fail in diskof ku.",
            "I believe that a file is inside a storage disk.",
        ),
    ] {
        round_trip(&language, source);
        assert_eq!(
            language.analyze(source).unwrap().english,
            english,
            "{source}"
        );
    }

    assert_ne!(
        round_trip(&language, "Mi vedi fail."),
        round_trip(&language, "Mi vedi na Fail.")
    );
    assert_ne!(
        round_trip(&language, "Mi bel ki fail in diskof ku."),
        round_trip(
            &language,
            "Mu na Filo fail ki mi bel ki ref in diskof ku ku."
        )
    );
    for source in [
        "Pre mi sahrani an fail an diskof.",
        "Fail in diskof va in arhiva.",
        "Fail set diskof",
        "Fail top mi vedi fail.",
        "Mi sahrani fail diskof va mi ne sahrani fail diskof.",
    ] {
        assert!(language.analyze(source).is_err(), "{source}");
    }
}

#[test]
fn changing_scope_strength_or_kind_changes_the_formal_meaning() {
    let language = Language::standard().unwrap();
    for (a, b) in [
        (
            "mi vedi tu va mi viv zo tu mov",
            "mi vedi tu va ki mi viv zo tu mov ku",
        ),
        ("ne ki mi vedi tu va mi viv ku", "ne mi vedi tu va mi viv"),
        ("kes mi vedi kesi", "kes mi vedi unk tu"),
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
        round_trip(&language, "mi vedi tu"),
        round_trip(&language, "Mi vedi tu.")
    );
    assert_eq!(
        round_trip(&language, "mi ne vedi tu"),
        round_trip(&language, "ne mi vedi tu")
    );
    assert_eq!(
        round_trip(&language, "mi gov sit hello tis"),
        round_trip(&language, "mi gov “hello”")
    );
}

#[test]
fn omitted_degree_leaves_strength_open_across_feelings_and_scopes() {
    let language = Language::standard().unwrap();
    let mut covered = BTreeSet::new();
    for row in rows(ROOTS) {
        let (root, source) = row.split_once('\t').unwrap();
        if language.words()[root].takes_degree() {
            let bare = source
                .strip_suffix('.')
                .unwrap_or(source)
                .strip_suffix(" forte")
                .unwrap_or_else(|| panic!("missing final forte in degree fixture for {root}"));
            let explicit = round_trip(&language, &format!("{bare} eni"));
            assert_eq!(round_trip(&language, bare), explicit, "{root}");
            assert_ne!(round_trip(&language, source), explicit, "{root}");
            assert_ne!(
                round_trip(&language, &format!("{bare} moder")),
                explicit,
                "{root}"
            );
            covered.insert(root);
        }
    }
    for (root, word) in language.words() {
        if word.takes_degree() {
            assert!(
                covered.contains(root.as_str()),
                "missing degree fixture for {root}"
            );
        }
    }
    for (bare, explicit) in [
        ("Mi ne amori tu.", "Mi ne amori tu eni."),
        ("Kes tu felis?", "Kes tu felis eni?"),
        ("mi amori tu va tu viv", "mi amori tu eni va tu viv"),
        ("mi amori tu aro nau", "mi amori tu eni aro nau"),
        (
            "ne ki mi amori tu zo tu felis ku",
            "ne ki mi amori tu eni zo tu felis eni ku",
        ),
        (
            "mi satis ki tu felis ku forte",
            "mi satis ki tu felis eni ku forte",
        ),
        (
            "mi satis tu felis forte",
            "mi satis ki tu felis forte ku eni",
        ),
    ] {
        assert_eq!(
            round_trip(&language, bare),
            round_trip(&language, explicit),
            "{bare}"
        );
        assert!(!language.analyze(bare).unwrap().english.contains("moderate"));
    }
    assert_ne!(
        round_trip(&language, "mi amori tu"),
        round_trip(&language, "mi amori tu 0.5")
    );
}

#[test]
fn combinations_keep_their_grouping_across_forms() {
    let language = Language::standard().unwrap();
    let clauses = ["mi viv", "tu mov", "mi vedi tu", "na meri audi tu"];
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
fn location_slots_distinguish_places_from_ordinary_objects() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Kes tu prisut kesi?", "Where are you?"),
        ("Mi prisut zdes.", "I am here."),
        ("Mi prisut stasion.", "I am at a station."),
        ("Pos tu prisut tamu.", "You will be there."),
        ("Me tu prihod zdes.", "Please come here."),
        ("Mi desea poydi tamu.", "I want to go there."),
        (
            "Kes pre tu prieha kesi avto?",
            "Where did you arrive in a car?",
        ),
        (
            "Kes tu prinesi kesi kesi?",
            "Who or what do you bring where?",
        ),
        ("Kes kesi poydi kesi?", "Who or what goes where?"),
        ("Mi asker ki kes tu prisut kesi ku.", "I ask where you are."),
        ("Mi smotri zdes.", "I look at this place."),
        ("Kes tu smotri kesi?", "Who or what do you look at?"),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
}

#[test]
fn natural_names_follow_sounds_and_keep_references_and_quotes_distinct() {
    let language = Language::standard().unwrap();
    let mut natural = language
        .discourse()
        .with_english_style(EnglishStyle::Natural);
    let text = "Na Alyona-Ivanovna vedi na Jora-Han.";
    let original = language.analyze(text).unwrap();
    assert_eq!(original.english, "Alyona Ivanovna sees Jora Han.");
    assert!(original.pronunciation.contains("ˈaljona"));
    assert!(original.pronunciation.contains("ˈʐora"));
    assert_eq!(round_trip(&language, text), original.meaning);
    let reading = natural.analyze(text).unwrap();
    assert_eq!(reading.meaning, original.meaning);
    assert_eq!(reading.english, "Alyona Ivanovna sees Zhora Khan.");
    assert_eq!(
        natural
            .translate_line("Tara gov “Jora”. Ela rabot.")
            .unwrap(),
        "Zhora Khan says “Jora”. Zhora Khan works."
    );
    assert_eq!(
        natural.translate_line("Na Aljona rabot.").unwrap(),
        "Alzhona works."
    );
}

#[test]
fn english_style_preserves_the_analysis_and_respects_explicit_subjects() {
    let language = Language::standard().unwrap();
    let mut exact = language.discourse();
    let mut natural = language
        .discourse()
        .with_english_style(EnglishStyle::Natural);
    for (source, expected) in [
        ("Mi nuz palto.", "I need a coat."),
        (
            "Mu ki ref ringola va nov mi va kosta 1.5 euro va juvelir prodav ref ku.",
            "A ring is new, costs 1.5 euros, and a jeweler sells that ring.",
        ),
        ("Pre mi timor tu.", "I feared you."),
        ("Ne mu per vedi mi.", "No person sees me."),
        (
            "Mi boltai kare mi ne postupa.",
            "I chatter, for I do not act deliberately.",
        ),
        ("Nau iulio.", "It is July."),
        ("Nau vespera.", "It is evening."),
        ("Na Vera jensina va moloden mi.", "Vera is a young woman."),
        (
            "Ela ne mit landledi ela.",
            "She does not meet her landlady.",
        ),
        (
            "Na Vera timor landledi na Vera.",
            "Vera fears her landlady.",
        ),
        ("Ela vergon forte.", "She is very ashamed."),
        ("Na Vera vedi na Vera.", "Vera sees herself."),
        ("Na Niko moloden tu.", "Niko is young according to you."),
        ("Ela anks.", "Niko is anxious."),
        ("Na Niko ne mujin.", "Niko is not a man."),
        ("Ela rabot.", "Niko works."),
        (
            "Mi vedi tu va rabot va tansa.",
            "I see you, work, and dance.",
        ),
        (
            "Mu ki ref mujin va sidet va bibe pivno ku.",
            "A man is seated and drinks beer.",
        ),
    ] {
        let a = exact.analyze(source).unwrap();
        let b = natural.analyze(source).unwrap();
        assert_eq!(a.meaning, b.meaning);
        assert_eq!(a.written, b.written);
        assert_eq!(a.pronunciation, b.pronunciation);
        assert_eq!(b.english, expected, "{source}");
    }
}

#[test]
fn lexicon_is_the_source_of_spelling_and_translations() {
    let updated = LEXICON
        .replace("question_value = \"kesi\"", "question_value = \"kera\"")
        .replace("[words.na]", "[words.nami]")
        .replace("[words.vedi]", "[words.veda]");
    let language = Language::from_sources(ALPHABET, &updated).unwrap();
    let analysis = language.analyze("Kes nami Mari veda kera?").unwrap();
    assert_eq!(analysis.written, "Kes nami Mari veda kera?");
    assert_eq!(analysis.english, "Who or what does Mari see?");
    round_trip(&language, &analysis.written);
    assert!(language.analyze("kes na mari vedi kesi").is_err());
}

#[test]
fn colliding_markers_word_forms_and_sound_mappings_fail_at_load_time() {
    let with_field = |root: &str, table: &str, field: &str| {
        let start = LEXICON.find(&format!("[words.{root}]")).unwrap();
        let entry = LEXICON[start..].split("\n\n").next().unwrap();
        let prefix = format!("{table} = {{ ");
        let updated = if entry.contains(&prefix) {
            entry.replacen(&prefix, &format!("{prefix}{field}, "), 1)
        } else {
            format!("{entry}\n{prefix}{field} }}")
        };
        LEXICON.replacen(entry, &updated, 1)
    };
    let edits = [
        LEXICON.replace(
            r#"english.natural = { verb = "fear", template = "{0} {verb} {1}" }"#,
            r#"english.natural = { verb = "fear", template = "{0} {verb}" }"#,
        ),
        with_field("vedi", "english.general", "phase_verb = \"stop\""),
        LEXICON.replace("phase_verb = \"stop\"", "phase_verb = \"finish up\""),
        with_field("vedi", "grammar", "optional_last = true"),
        with_field("sinistra", "grammar", "optional_last = true"),
        with_field("vedi", "english.general", "subject_possessive = \"his\""),
        with_field("per", "english.general", "subject_possessive = \"she\""),
        with_field("per", "english.general", "bare_plural = true"),
        LEXICON.replace("action_link = \"ready to\"", "action_link = \"ready\""),
        with_field("mama", "grammar", "action_link = true"),
        with_field("odi", "grammar", "time_position = \"open\""),
        with_field("vedi", "grammar", "time_position = \"past\""),
        LEXICON.replace("locative = \"here\"", "locative = \" \""),
        with_field("tumi", "english.general", "locative = \"here\""),
        with_field("vedi", "grammar", "place_slot = 1"),
        LEXICON.replace("place_slot = 2", "place_slot = 0"),
        LEXICON.replace("reflexive = \"yourselves\"", "reflexive = \" \""),
        with_field("tumi", "grammar", "roles = [\"Food\"]"),
        with_field("vedi", "english.general", "plural = \"faces\""),
        with_field("vedi", "english.general", "bare = \"vision\""),
        with_field("mama", "english.general", "bare = \"mother\""),
        with_field("vedi", "grammar", "class = true"),
        LEXICON.replace(
            ", class = true }\nenglish.general = { plural = \"people\"",
            " }\nenglish.general = { plural = \"people\"",
        ),
        LEXICON.replace("plural = \"people\"", "plural = \" \""),
        LEXICON.replace("english.general = { plural = \"people\" }", ""),
        with_field("vedi", "grammar", "roles = [\"Storage\"]"),
        with_field("per", "grammar", "roles = [\"Count\"]"),
        with_field("per", "grammar", "roles = [\"UnknownRole\"]"),
        with_field(
            "vedi",
            "english.general",
            "count_noun = [\"part\", \"parts\"]",
        ),
        with_field(
            "vedi",
            "english.general",
            "currency_unit = [\"coin\", \"coins\"]",
        ),
        LEXICON.replacen(", dimension = \"length\"", "", 1),
        with_field("vedi", "grammar", "dimension = \"mass\""),
        with_field("vedi", "grammar", "same_dimension = true"),
        LEXICON.replace("question_value = \"kesi\"", "question_value = \"ku\""),
        LEXICON.replace("[words.audi]", "[words.vedi]"),
        with_field("afek", "grammar", "marker = \"name\""),
        LEXICON.replace("ke = \"kes\"", "ku = \"kes\""),
        LEXICON.replace("ke = \"kes\"", "me = \"kes\""),
        LEXICON.replace("ke = \"kes\"", "ke = \"dudo\""),
        LEXICON.replace("default_intensity = \"eni\"", "default_intensity = \"sol\""),
    ];
    for source in edits {
        assert!(Language::from_sources(ALPHABET, &source).is_err());
    }
    let broken_alphabet = ALPHABET.replace("pronunciation = \"ʐ\"", "pronunciation = \"x\"");
    assert!(Language::from_sources(&broken_alphabet, LEXICON).is_err());
}

#[test]
fn new_words_compose_without_engine_changes() {
    let lexicon = format!(
        "{LEXICON}\n{}",
        r#"
[words.testbeki]
gloss = "welcome"
definition = "Greet an arriving guest and receive them as a guest."
grammar = { result = "Proposition", takes = ["Entity", "Entity"] }
english.exact = { verb = "welcome", template = "{0} {verb} {1}" }

[words.testsestra]
gloss = "sister of"
definition = "Denotes the contextually designated sister of the stated person."
grammar = { result = "Entity", takes = ["Entity"] }
english.exact = { template = "the sister of {0}" }

[words.testtransa]
gloss = "transfer"
definition = "The coordinator transfers an item from its old holder to its new holder at the stated instant."
grammar = { result = "Proposition", takes = ["Entity", "Entity", "Entity", "Entity", "Instant"] }
english.exact = { verb = "transfer", template = "{0} {verb} {1} from {2} to {3} at {4}" }
"#
    );
    let language = Language::from_sources(ALPHABET, &lexicon).unwrap();
    let analysis = language.analyze("Na Lani testbeki tu.").unwrap();
    assert_eq!(analysis.english, "Lani welcomes you.");
    round_trip(&language, &analysis.written);
    let analysis = language
        .analyze("Mi testbeki ki na Mari testsestra ku.")
        .unwrap();
    assert_eq!(analysis.english, "I welcome the sister of Mari.");
    round_trip(&language, &analysis.written);

    let source = "Na Vera testtransa hleb na Lani ki na Mari testsestra ku 2028-02-29T08:30:00Z.";
    let analysis = language.analyze(source).unwrap();
    assert_eq!(
        analysis.english,
        "Vera transfers bread from Lani to the sister of Mari at 08:30 UTC on February 29, 2028."
    );
    let Meaning::Word { root, arguments } = round_trip(&language, source) else {
        panic!("Expected a transfer with five arguments");
    };
    assert_eq!(root, "testtransa");
    assert_eq!(arguments.len(), 5);
    assert!(matches!(&arguments[3], Meaning::Word { root, .. } if root == "testsestra"));
    assert!(
        matches!(&arguments[4], Meaning::Temporal { value, interval: false } if value == "2028-02-29T08:30:00Z")
    );
    let appointment =
        "Na Vera testtransa hleb na Lani ki na Mari testsestra ku 25 oktober 2026 at 2:30";
    let error = language.analyze(appointment).unwrap_err();
    assert!(error.detail().contains("Expected Instant"));
    let early = round_trip(&language, &format!("{appointment} utu+2."));
    let late = round_trip(&language, &format!("{appointment} utu+1."));
    assert_ne!(early, late);
}

#[test]
fn occurrence_order_rejects_propositions_without_event_boundaries() {
    let language = Language::standard().unwrap();
    round_trip(&language, "Mi rabot dopo tu rabot.");
    round_trip(&language, "Mi rabot dopo fin ki tu rabot ku.");
    for source in [
        "Mi rabot dopo tu ne ven na Stasion",
        "Mi rabot dopo ki tu viv zo tu rabot ku",
        "Mi rabot dopo tu rabot dopo na Vera rabot",
    ] {
        let phonemes = language
            .alphabet()
            .pronounce(&source.to_ascii_lowercase())
            .unwrap();
        for error in [
            language.analyze(source).unwrap_err(),
            language.analyze_spoken(&phonemes).unwrap_err(),
        ] {
            assert!(
                error.detail().contains("each describe one occurrence"),
                "{error}"
            );
        }
    }
}

#[test]
fn past_forms_follow_the_english_verb_across_distinct_senses() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Pre sol lumina.", "The sun emitted visible light."),
        ("Pre mi preferi kafe teya.", "I preferred coffee over tea."),
        ("Pre konserta okura.", "A concert occurred."),
        (
            "Pre karta mestira sumarka.",
            "An identification card fit inside a wallet.",
        ),
        (
            "Pre avtobus bigera avto.",
            "A bus took up more space than a car.",
        ),
        (
            "Pre velo maluma avto.",
            "A bicycle took up less space than a car.",
        ),
        ("Pre slovo referta mi.", "A word referred to me."),
        ("Pre kniga istorik.", "A book dealt with history."),
        ("Pre avto elektrik.", "A car ran on electricity."),
        ("Pre mi vedi endtip stolik.", "I saw a table's end."),
        (
            "Pre mi jdi endtaym konserta.",
            "I waited for a concert's end time.",
        ),
    ] {
        assert_eq!(
            language.analyze(source).unwrap().english,
            expected,
            "{source}"
        );
    }
}

#[test]
fn time_scopes_reject_conflicting_tenses_and_repeated_anchors() {
    let language = Language::standard().unwrap();
    for source in [
        "Pre mi mit tu aro doman",
        "Pre mi mit tu aro domutro",
        "Pos mi rabot aro previk",
        "Pre ki mi rabot aro posmes ku",
        "Pos mi rabot aro yernayt",
        "Mi rabot aro nauvik aro odi",
        "Pre ki mi mit tu aro doman ku",
        "Pos mi mit tu aro nau",
        "Pre ki mi parti na Stasion dopo tu ven na Stasion aro doman ku",
        "Pre mi rabot dopo tu rabot aro doman",
        "Mi rabot aro nau dopo tu rabot aro doman",
        "Ki pre mi rabot va pos tu rabot ku aro odi",
        "Mi rabot aro yeri aro doman",
    ] {
        let phonemes = language
            .alphabet()
            .pronounce(&source.to_ascii_lowercase())
            .unwrap();
        for error in [
            language.analyze(source).unwrap_err(),
            language.analyze_spoken(&phonemes).unwrap_err(),
        ] {
            assert!(
                error.detail().contains("conflicting time constraints")
                    || error.detail().contains("single time anchor"),
                "{error}"
            );
        }
    }
    round_trip(&language, "Pre mi mit tu aro yeri.");
    round_trip(
        &language,
        "Pos ki mi parti na Stasion dopo tu ven na Stasion aro yeri ku.",
    );
    round_trip(&language, "Mi rabot aro 25 oktober 2026 at 2:30.");
    round_trip(&language, "Pre mi rabot va pos tu rabot.");
    round_trip(&language, "Ki pre mi rabot va pre tu rabot ku aro odi.");
    round_trip(&language, "Pos mi rabot dopo tu rabot aro nau.");
}

#[test]
fn named_periods_supply_tense_only_when_the_period_fixes_it() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Mi vedi tu aro yernayt.", "I saw you last night."),
        (
            "Kes tu mit mi aro domutro?",
            "Will you meet me tomorrow morning?",
        ),
        ("Mi ne rabot aro previk.", "I did not work last week."),
        ("Mi rabot aro nauvik.", "I work this week."),
        ("Pre mi rabot aro odutro.", "I worked this morning."),
        ("Pos mi rabot aro odutro.", "I will work this morning."),
        (
            "Mi asker ki kes tu mit mi aro posmes ku.",
            "I ask whether you will meet me next month.",
        ),
        ("Odi pot naugod.", "Today is within this year."),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
    let renamed = LEXICON.replace("[words.posmes]", "[words.futurmes]");
    let renamed = Language::from_sources(ALPHABET, &renamed).unwrap();
    assert_eq!(
        renamed.analyze("Mi rabot aro futurmes.").unwrap().english,
        "I will work next month."
    );
    assert!(renamed.analyze("Pre mi rabot aro futurmes.").is_err());
}

#[test]
fn unresolved_values_do_not_imply_identity() {
    let language = Language::standard().unwrap();
    for target in ["vak", "hid", "unk tu"] {
        round_trip(
            &language,
            &format!("Mi vedi {target} va mi ne vedi {target}."),
        );
    }
    let error = language
        .analyze("Mi vedi na Niko va mi ne vedi na Niko.")
        .unwrap_err();
    assert!(error.detail().contains("asserts a claim and its negation"));
}

#[test]
fn coordination_keeps_scope_and_subject_visible() {
    let language = Language::standard().unwrap();
    let outside = language.analyze("Mi bel tu viv va rabot.").unwrap();
    let inside = language.analyze("Mi bel ki tu viv va rabot ku.").unwrap();
    assert_eq!(outside.written, "Mi bel ki tu viv ku va mi rabot.");
    assert_eq!(outside.english, "I believe that you are alive, and I work.");
    assert_eq!(inside.english, "I believe that you are alive and work.");
    assert_ne!(
        round_trip(&language, &outside.written),
        round_trip(&language, &inside.written)
    );
}

#[test]
fn questions_keep_the_participant_and_time_slots_together() {
    let language = Language::standard().unwrap();
    let source = "Kes kesi mit tu aro kesi?";
    let query = |kind| Meaning::QuestionValue { kind };
    use systean_core::Kind;
    let Meaning::Word { arguments, .. } = round_trip(&language, source) else {
        panic!("Expected a question");
    };
    let [Meaning::Word { root, arguments }] = arguments.as_slice() else {
        panic!("Expected the time anchor inside the question");
    };
    assert_eq!(root, "aro");
    assert_eq!(arguments[1], query(Kind::Temporal));
    let Meaning::Word { arguments, .. } = &arguments[0] else {
        panic!("Expected the meeting predicate");
    };
    assert_eq!(arguments[0], query(Kind::Entity));
    assert_eq!(
        language.analyze(source).unwrap().english,
        "Who or what meets you, and when?"
    );
    assert_eq!(
        language
            .analyze("Mi asker ki kes kesi mit tu aro kesi ku.")
            .unwrap()
            .english,
        "I ask who or what meets you and when."
    );
}

#[test]
fn omitted_actors_match_explicit_clauses_in_both_forms() {
    let language = Language::standard().unwrap();
    for (short, full) in [
        ("Mi desea zasni.", "Mi desea ki mi zasni ku."),
        ("Kes tu desea rabot?", "Kes tu desea ki tu rabot ku?"),
        ("Mi desea vedi mama tu.", "Mi desea ki mi vedi mama tu ku."),
        ("Mi rogata tu ajuta mi.", "Mi rogata tu ki tu ajuta mi ku."),
        ("Pre mi oferi ajuta tu.", "Pre mi oferi ki mi ajuta tu ku."),
        (
            "Pre mi useva klaver otper dvera.",
            "Pre mi useva klaver ki mi otper dvera ku.",
        ),
        (
            "Mi intenda traia ne zasni.",
            "Mi intenda ki mi traia ki mi ne zasni ku ku.",
        ),
        (
            "Pre mi rogata na Vera ne parti ofis.",
            "Pre mi rogata na Vera ki na Vera ne parti ofis ku.",
        ),
    ] {
        assert_eq!(round_trip(&language, short), round_trip(&language, full));
        assert_eq!(language.analyze(full).unwrap().written, short);
    }
    for (a, b) in [
        ("Mi desea zasni.", "Mi desea tu zasni."),
        ("Mi desea ne rabot.", "Mi ne desea rabot."),
        (
            "Mi desea rabot va ajuta tu.",
            "Mi desea ki mi rabot va ajuta tu ku.",
        ),
    ] {
        assert_ne!(round_trip(&language, a), round_trip(&language, b));
    }
    for invalid in [
        "Mi desea medik.",
        "Mi bel zasni.",
        "Mi rogata medik ajuta mi.",
        "Mi desea ki zasni ku.",
        "Mi traia sahrani fail kniga.",
    ] {
        assert!(language.analyze(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn omitting_a_final_participant_preserves_every_explicit_role() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Mi rabot.", "I work."),
        ("Mi rabot zdes.", "I work here."),
        ("Mama mi rabot bolnitsa.", "My mother works at a hospital."),
        ("Mi mit tu.", "I meet you."),
        ("Mi mit tu tamu.", "I meet you there."),
        ("Mi prigota mit tu zdes.", "I am ready to meet you here."),
        ("Kes tu nuz rabot kesi?", "Where do you need to work?"),
        (
            "Kes tu rabot kesi aro kesi?",
            "Where do you work, and when?",
        ),
        (
            "Kes tu mit mi kesi aro domutro?",
            "Where will you meet me tomorrow morning?",
        ),
        ("Pre mi sahrani fail.", "I saved a file."),
        (
            "Pre mi sahrani fail diskof.",
            "I saved a file to a storage disk.",
        ),
        (
            "Pre mi sahrani fail aro yerutro.",
            "I saved a file yesterday morning.",
        ),
        ("Mi nuz sahrani fail.", "I need to save a file."),
        (
            "Mi nuz sahrani fail aro domutro.",
            "I will need to save a file tomorrow morning.",
        ),
        ("Kes tu nuz sahrani kesi?", "What data do you need to save?"),
        (
            "Kes tu sahrani fail kesi?",
            "Which storage location do you save a file to?",
        ),
        ("Pre mi poluts pismo.", "I received a letter."),
        (
            "Pre mi poluts imeil na Vera.",
            "I received an email message from Vera.",
        ),
        ("Pre mi prinesi kniga.", "I brought a book."),
        ("Pre mi parkira avto.", "I parked a car."),
        ("Pre mi duplika fail.", "I copied a file."),
        ("Pre mi zagruzi fail.", "I downloaded a file."),
        ("Pre mi rezervi fail.", "I made a backup of a file."),
        (
            "Pre mi sahrani fail va pre mi zagruzi foto.",
            "I saved a file and I downloaded a photograph.",
        ),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
    assert_eq!(
        round_trip(&language, "Mi nuz ki mi sahrani fail ku."),
        round_trip(&language, "Mi nuz sahrani fail.")
    );
    for invalid in [
        "Pre mi sahrani.",
        "Pre mi sahrani diskof.",
        "Pre mi sahrani fail kniga.",
        "Pre mi sahrani fail diskof memkard.",
        "Pre mi sahrani fail 3.",
        "Mi sahrani fail va mi ne sahrani fail.",
        "Pre mi poloji kniga.",
        "Mi nuz sahrani.",
    ] {
        assert!(language.analyze(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn nouns_and_actions_have_distinct_readings_with_the_same_verb() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Mi nuz medik.", "I need a physician."),
        ("Mi nuz dokviz.", "I need to see a doctor."),
        ("Mi nuz mama tu.", "I need your mother."),
        ("Mama mi nuz rabot.", "My mother needs to work."),
        (
            "Medik nuz prigota rabot.",
            "A physician needs to be ready to work.",
        ),
        (
            "Kes kesi prigota ajuta mi?",
            "Who or what is ready to help me?",
        ),
        (
            "Kes tu pozvola parti ofis?",
            "Do you have permission to leave an office?",
        ),
        (
            "Kes pos tu sposen plavat?",
            "Will you have the skills to swim?",
        ),
        ("Pre mi obyazan rabot.", "I had a duty to work."),
        ("Pre mi natsina legita kniga.", "I began to read a book."),
        ("Mi prodolja traia plavat.", "I continue to try to swim."),
        (
            "Mi gotovsa sahrani fail diskof.",
            "I prepare to save a file to a storage disk.",
        ),
        ("Mi nuz ne zasni.", "I need not to fall asleep."),
        ("Mi ne nuz zasni.", "I do not need to fall asleep."),
        ("Vami nuz umiva.", "We need to wash our faces."),
        ("Mi nuz vedi mi.", "I need to see myself."),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
    for (short, full) in [
        (
            "Mi nuz sahrani fail diskof.",
            "Mi nuz ki mi sahrani fail diskof ku.",
        ),
        ("Mi prigota ne zasni.", "Mi prigota ki mi ne zasni ku."),
        ("Mi nuz voda.", "Mi nuz ki voda ku."),
    ] {
        assert_eq!(round_trip(&language, short), round_trip(&language, full));
    }
    let (parts, _) = document_round_trip(&language, "Mi nuz rabot.");
    assert_eq!(parts[0].words[2].role, "Argument 2 of nuz · Proposition");
    for invalid in [
        "Mi nuz tu rabot.",
        "Mi nuz ki tu rabot ku.",
        "Mi nuz ki mi medik ku.",
        "Mi nuz ki 3 ku.",
        "Mi nuz ne medik.",
        "Mi nuz ki mi rabot va ajuta tu ku.",
        "Mi nuz ki pre mi rabot ku.",
        "Medik nuz ki medik rabot ku.",
        "Mi nuz sahrani fail kniga.",
        "Medik nuz tekuva.",
        "Medik nuz natsina tekuva.",
    ] {
        assert!(language.analyze(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn plural_food_names_and_counted_servings_agree_independently() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Pre mi edi frayzi.", "I ate French fries."),
        ("Frayzi sveji.", "French fries are freshly prepared."),
        ("Kes frayzi sveji?", "Are French fries freshly prepared?"),
        ("Frayzi ne sveji.", "No French fries are freshly prepared."),
        ("Pureya varen.", "Mashed potatoes are cooked."),
        ("Mi ne edi frayzi.", "I do not eat any French fries."),
        (
            "Rov 1 frayzi in korob.",
            "Exactly 1 serving of French fries is inside a box.",
        ),
        (
            "Rov 2 frayzi in korob.",
            "Exactly 2 servings of French fries are inside a box.",
        ),
        ("Pre mi edi tostik.", "I ate toast."),
        ("Pre mi bibe bulion.", "I drank broth."),
        ("Mi nuz edimer.", "I need a unit of measurement."),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
    for source in ["Mi bibe frayzi.", "Mi bibe srimpi.", "Mi bibe pureya."] {
        assert!(language.analyze(source).is_err(), "{source}");
    }
}

#[test]
fn quantified_subjects_keep_agreement_and_scope_in_questions() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        (
            "Kes ra avto elektrik?",
            "Does every car run on electricity?",
        ),
        ("Kes mu medik rabot?", "Does at least one physician work?"),
        ("Kes mini 2 medik rabot?", "Do at least 2 physicians work?"),
        ("Kes maks 1 medik rabot?", "Does at most 1 physician work?"),
        (
            "Kes rov 2 medik prigota ajuta tu?",
            "Are exactly 2 physicians ready to help you?",
        ),
        (
            "Kes rov 2 medik nuz umiva?",
            "Do exactly 2 physicians need to wash their faces?",
        ),
        ("Kes ra per medik?", "Is every person a physician?"),
        (
            "Pre mi sprosit tu ki kes ra avto elektrik ku.",
            "I asked you whether every car runs on electricity.",
        ),
        (
            "Ne ra avto elektrik.",
            "It is not true that every car runs on electricity.",
        ),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
    }
    let (written, _) = document_round_trip(&language, "Kes ra avto elektrik?");
    for word in &written[0].words {
        assert!(!word.english.is_empty(), "{}", word.surface);
    }
}

#[test]
fn questions_move_the_object_of_an_infinitive_only_once() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Kes tu nuz legita kesi?", "What do you need to read?"),
        ("Kes tu desea poydi kesi?", "Where do you want to go?"),
        (
            "Kes tu desea mi legita kesi?",
            "What do you want me to read?",
        ),
        (
            "Kes tu rogata mi legita kesi?",
            "What do you ask me to read?",
        ),
        (
            "Kes tu nuz traia legita kesi?",
            "What do you need to try to read?",
        ),
        (
            "Kes tu nuz legita kesi aro domutro?",
            "What will you need to read tomorrow morning?",
        ),
        (
            "Kes pre tu prigota legita kesi?",
            "What were you ready to read?",
        ),
        (
            "Kes tu nuz sahrani kesi diskof?",
            "What data do you need to save to a storage disk?",
        ),
        (
            "Pre mi sprosit tu ki kes tu nuz legita kesi ku.",
            "I asked you what you need to read.",
        ),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written[0].analysis.english, expected, "{source}");
        let query = written[0]
            .words
            .iter()
            .find(|word| word.surface == "kesi")
            .unwrap();
        assert_eq!(query.english.len(), 1, "{source}");
    }
}

#[test]
fn infinitives_preserve_the_actor_tense_and_scope() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Mi desea ki mi vedi mi ku.", "I want to see myself."),
        ("Mi ne desea ki mi rabot ku.", "I do not want to work."),
        ("Mi desea ki tu ne rabot ku.", "I want you not to work."),
        (
            "Pre mi intenda ki mi traia ki mi otper dvera ku ku.",
            "I intended to try to unlock a door.",
        ),
        (
            "Pre mi rogata tu ki tu ne otper dvera ku.",
            "I asked you not to unlock a door.",
        ),
        (
            "Pre mi rogata tu ki na Vera rabot ku.",
            "I asked you to act so that Vera works.",
        ),
        (
            "Pre mi rogata medik ki medik rabot ku.",
            "I asked a physician to act so that a physician works.",
        ),
        (
            "Mi desea ki medik ne rabot ku.",
            "I want it to be the case that no physician works.",
        ),
        (
            "Mi desea ki pre tu rabot ku.",
            "I want it to be the case that you worked.",
        ),
    ] {
        round_trip(&language, source);
        assert_eq!(
            language.analyze(source).unwrap().english,
            expected,
            "{source}"
        );
    }
    let invalid = LEXICON.replace("infinitive = \"independent\"", "infinitive = \"object\"");
    assert!(Language::from_sources(ALPHABET, &invalid).is_err());
}

#[test]
fn english_keeps_the_queried_intensity_in_scope() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("Kes tu simpat mi kesi?", "How much do you like me?"),
        ("Mi ne simpat tu forte.", "I do not like you very much."),
        (
            "Pre mi enjora konserta leto.",
            "I enjoyed a concert a little.",
        ),
        (
            "Pre mi enjora konserta moder.",
            "I enjoyed a concert a fair amount.",
        ),
        (
            "Pre mi enjora konserta vasto.",
            "I enjoyed a concert immensely.",
        ),
        (
            "Mi asker ki kes tu simpat mi kesi ku.",
            "I ask how much you like me.",
        ),
        (
            "Kes tu enjora kesi kesi?",
            "Who or what do you enjoy at what intensity?",
        ),
        (
            "Kes tu amori mi kesi?",
            "How strongly do you feel a lasting attachment to me?",
        ),
        (
            "Kes kesi amori mi kesi?",
            "Who or what feels a lasting attachment to me at what intensity?",
        ),
        (
            "Kes mi amori kesi kesi?",
            "Who or what do I feel a lasting attachment to at what intensity?",
        ),
        (
            "Kes pre kesi amori kesi kesi aro kesi?",
            "Who or what felt a lasting attachment to whom or what at what intensity, and when?",
        ),
        (
            "Mi asker ki kes kesi amori mi kesi aro kesi ku.",
            "I ask who or what feels a lasting attachment to me at what intensity and when.",
        ),
        (
            "Kes mi ne amori tu kesi?",
            "For which intensity is the following true: I do not feel a lasting attachment to you at that intensity?",
        ),
    ] {
        round_trip(&language, source);
        assert_eq!(
            language.analyze(source).unwrap().english,
            expected,
            "{source}"
        );
    }

    let analysis = language
        .inspect("Kes kesi amori mi kesi aro kesi?", false)
        .unwrap();
    let english = analysis.analysis.english.encode_utf16().collect::<Vec<_>>();
    let queries = analysis
        .words
        .iter()
        .filter(|word| word.surface == "kesi")
        .flat_map(|word| &word.english)
        .map(|range| String::from_utf16(&english[range.start..range.end]).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(queries, ["Who or what", "what intensity", "when"]);
}

#[test]
fn reason_modifiers_preserve_the_utterance_ending() {
    let language = Language::standard().unwrap();
    for (with_ending, without_ending) in [
        (
            "Kes tu audi mi kare mi gov “pruve”?",
            "Kes tu audi mi kare mi gov “pruve”",
        ),
        (
            "Da tu audi mi kare mi gov “pruve”!",
            "Da tu audi mi kare mi gov “pruve”",
        ),
    ] {
        let analysis = language.analyze(without_ending).unwrap();
        assert_eq!(analysis.written, with_ending);
        assert_eq!(round_trip(&language, with_ending), analysis.meaning);
    }
}

#[test]
fn reasons_attach_to_assertions_and_preserve_their_references() {
    let language = Language::standard().unwrap();
    let source = "Na Vera viv kare tu rabot. Ela mov.";
    let (written, _) = document_round_trip(&language, source);
    assert_eq!(
        written[0].analysis.english,
        "I say this because you work. Vera is alive."
    );
    assert_eq!(written[1].analysis.english, "Vera moves.");

    let introduction = "Mu na Neri per ki ref viv ku kare mi viv.";
    let (written, _) =
        document_round_trip(&language, &format!("{introduction} Ref na Neri rabot."));
    assert_eq!(written[1].analysis.english, "Neri works.");
    let error = language
        .inspect_text(&format!("{introduction} Ret. Ref na Neri rabot."), false)
        .unwrap_err();
    assert!(error.detail().contains("was withdrawn"), "{error}");

    for rejected in [
        "Na Vera kare mi viv.",
        "Vak kare mi viv.",
        "Mi bel ki tu viv kare mi rabot ku.",
    ] {
        assert!(language.analyze(rejected).is_err(), "{rejected}");
    }
}

#[test]
fn any_intensity_stays_inside_predicate_scope() {
    let language = Language::standard().unwrap();
    let source = "Mi ne amori tu eni.";
    let Meaning::Word { root, arguments } = round_trip(&language, source) else {
        panic!("Expected predicate negation");
    };
    assert_eq!(root, "ne");
    let [Meaning::Word { root, arguments }] = arguments.as_slice() else {
        panic!("Expected an attachment predicate");
    };
    assert_eq!(root, "amori");
    assert!(matches!(&arguments[2], Meaning::Word { root, .. } if root == "eni"));
    assert_eq!(
        language.analyze(source).unwrap().meaning,
        round_trip(&language, "Mi ne amori tu.")
    );
    round_trip(&language, "Mi amori tu va mi ne amori tu moder.");
    assert!(
        language
            .analyze("Mi amori tu va mi ne amori tu eni.")
            .is_err()
    );
    assert_eq!(
        language.analyze("Kes tu romat mi eni?").unwrap().english,
        "Do you feel a romantic attraction to me at any intensity?"
    );
}

#[test]
fn critical_words_are_separated_by_multiple_phoneme_edits() {
    let language = Language::standard().unwrap();
    let phonemes = |root| {
        language
            .alphabet()
            .pronounce(root)
            .unwrap()
            .chars()
            .collect::<Vec<_>>()
    };
    for protected in ["kes", "morta"] {
        let sound = phonemes(protected);
        for root in language
            .words()
            .keys()
            .filter(|root| root.as_str() != protected)
        {
            let other = phonemes(root);
            let (short, long) = if sound.len() <= other.len() {
                (&sound, &other)
            } else {
                (&other, &sound)
            };
            let mut differences = short.iter().zip(long).filter(|(left, right)| left != right);
            let within_one_edit = match long.len() - short.len() {
                0 => differences.nth(1).is_none(),
                1 => {
                    let shared = short
                        .iter()
                        .zip(long)
                        .take_while(|(left, right)| left == right)
                        .count();
                    short[shared..] == long[shared + 1..]
                }
                _ => false,
            };
            assert!(
                !within_one_edit,
                "`{protected}` and `{root}` are within one phoneme edit"
            );
        }
    }
}

#[test]
fn written_aliases_canonicalize_without_entering_spoken_grammar() {
    let language = Language::standard().unwrap();
    for (alias, canonical, old_speech) in [
        ("Ke tu audi mi?", "Kes tu audi mi?", "ke tu audi mi"),
        ("Tu mor.", "Tu morta.", "tu mor"),
        (
            "Mi don tipmon servitar.",
            "Mi don gratuo servitar.",
            "mi don tipmon servitar",
        ),
    ] {
        let analysis = language.analyze(alias).unwrap();
        assert_eq!(analysis.written, canonical);
        assert_eq!(round_trip(&language, alias), analysis.meaning);
        assert!(
            language
                .analyze_spoken(old_speech)
                .unwrap_err()
                .detail()
                .contains("written alias")
        );
    }
    round_trip(&language, "Na Ke gov “ke mor”.");
}

#[test]
fn adjacent_numbers_keep_the_boundary_when_the_short_forms_would_merge() {
    let lexicon = format!(
        "{LEXICON}\n{}",
        r#"
[words.fer]
gloss = "multiply"
definition = "Multiply the first stated number by the second."
grammar = { result = "Proposition", takes = ["Entity", "Number", "Number"] }
english.exact = { verb = "multiply", template = "{0} {verb} {1} by {2}" }
"#
    );
    let language = Language::from_sources(ALPHABET, &lexicon).unwrap();
    let source = "Mi fer 0.2 3.";
    let analysis = language.analyze(source).unwrap();
    assert_eq!(analysis.english, "I multiply 0.2 by 3.");
    assert_eq!(analysis.pronunciation, "mi fer num nul dot dva ˈfinum tri");
    assert_eq!(round_trip(&language, source), analysis.meaning);
}

#[test]
fn spoken_frames_keep_local_clocks_separate_from_following_values() {
    let lexicon = format!(
        "{LEXICON}\n{}",
        r#"
[words.progr]
gloss = "schedule"
definition = "Schedules the stated count at the stated temporal value."
grammar = { result = "Proposition", takes = ["Entity", "Temporal", "Count"] }
english.exact = { verb = "schedule", template = "{0} {verb} {2} for {1}" }

[words.period]
gloss = "record"
definition = "Records two temporal values in the stated order."
grammar = { result = "Proposition", takes = ["Entity", "Temporal", "Temporal"] }
english.exact = { verb = "record", template = "{0} {verb} {1} and {2}" }
"#
    );
    let language = Language::from_sources(ALPHABET, &lexicon).unwrap();
    for source in [
        "Mi progr 29 fevral 2028 at 8:30 3.",
        "Mi progr doman at 8:30 3.",
        "Mi progr doman at 8:30 til 9:15 3.",
        "Mi period 29 fevral 2028 at 8:30 1 marte 2028.",
    ] {
        let analysis = language.analyze(source).unwrap();
        assert_eq!(round_trip(&language, source), analysis.meaning);
        assert_eq!(analysis.written, source);
        assert!(analysis.pronunciation.contains(" ku "), "{source}");
    }

    for source in [
        "Mi progr 29 fevral 2028 at 8:30:45 3.",
        "Mi progr 29 fevral 2028 at 8:30 utu 3.",
        "Mi progr 29 fevral 2028 at 8:30 12.",
    ] {
        let analysis = language.analyze(source).unwrap();
        assert_eq!(round_trip(&language, source), analysis.meaning);
        assert!(!analysis.pronunciation.contains(" ku "), "{source}");
    }
}

#[test]
fn inspection_tracks_reordering_repetition_and_split_translations() {
    let language = Language::standard().unwrap();
    let select = |text: &str, span: systean_core::TextRange| {
        String::from_utf16(&text.encode_utf16().collect::<Vec<_>>()[span.start..span.end]).unwrap()
    };
    for (source, expected) in [
        (
            "Kes bilet kosta kesi euro?",
            vec![
                ("Kes", vec!["does", "?"]),
                ("bilet", vec!["a ticket"]),
                ("kosta", vec!["cost"]),
                ("kesi", vec!["How many"]),
                ("euro", vec!["euros"]),
            ],
        ),
        (
            "Kes tu audi mi?",
            vec![
                ("Kes", vec!["Do", "?"]),
                ("tu", vec!["you"]),
                ("audi", vec!["hear"]),
                ("mi", vec!["me"]),
            ],
        ),
        (
            "Mi vedi mi.",
            vec![
                ("Mi", vec!["I"]),
                ("vedi", vec!["see"]),
                ("mi", vec!["myself"]),
            ],
        ),
        (
            "Mi amori tu forte.",
            vec![
                ("Mi", vec!["I"]),
                ("amori", vec!["feel", "lasting attachment to"]),
                ("tu", vec!["you"]),
                ("forte", vec!["a strong"]),
            ],
        ),
        (
            "Mi ne amori tu.",
            vec![
                ("Mi", vec!["I"]),
                ("ne", vec!["do", "not"]),
                ("amori", vec!["feel a lasting attachment to"]),
                ("tu", vec!["you"]),
            ],
        ),
        (
            "Mi ne vedi tu.",
            vec![
                ("Mi", vec!["I"]),
                ("ne", vec!["do", "not"]),
                ("vedi", vec!["see"]),
                ("tu", vec!["you"]),
            ],
        ),
    ] {
        let inspected = language.inspect(source, false).unwrap();
        assert_eq!(inspected.analysis, language.analyze(source).unwrap());
        let pairs = inspected
            .words
            .iter()
            .map(|word| {
                assert_eq!(
                    select(&inspected.analysis.written, word.written),
                    word.surface
                );
                let pieces = word
                    .english
                    .iter()
                    .map(|range| select(&inspected.analysis.english, *range))
                    .collect::<Vec<_>>();
                (word.surface.as_str(), pieces)
            })
            .collect::<Vec<_>>();
        assert_eq!(pairs.len(), expected.len(), "{source}");
        for ((written, translation), (expected_word, expected_translation)) in
            pairs.into_iter().zip(expected)
        {
            assert_eq!(written, expected_word, "{source}");
            assert_eq!(translation, expected_translation, "{source} · {written}");
        }
    }
}

#[test]
fn the_pronunciation_guide_keeps_quoted_text_readable() {
    let language = Language::standard().unwrap();
    let first = "Mi vestel “Я у входа 3.” tu va tu vestel “OK!” mi.";
    let analysis = language.analyze(first).unwrap();
    assert_eq!(
        analysis.reading.as_deref(),
        Some("/mi ˈvestel sit/ “Я у входа 3.” /tis tu va tu ˈvestel sit/ “OK!” /tis mi/")
    );
    assert_eq!(
        language.analyze_spoken(&analysis.pronunciation).unwrap(),
        analysis
    );
    assert!(language.analyze("Mi gov “sal”.").unwrap().reading.is_none());
}

#[test]
fn text_keeps_quoted_punctuation_and_decimals_inside_their_sentences() {
    let language = Language::standard().unwrap();
    let input = "Da tu skrib “vestel”! Mi amuz ki tu gov “manda? 🙂” ku vasto. 2.5 l.";
    let inspections = language.inspect_text(input, false).unwrap();
    assert_eq!(inspections.len(), 3);
    assert_eq!(inspections[0].analysis.english, "Write “vestel”!");
    assert_eq!(
        inspections[1].analysis.written,
        "Mi amuz ki tu gov “manda? 🙂” ku vasto."
    );
    assert_eq!(inspections[2].analysis.english, "2.5 liters");

    let phonemes = inspections
        .iter()
        .map(|part| part.analysis.pronunciation.as_str())
        .collect::<Vec<_>>()
        .join(" du ");
    let spoken = language
        .inspect_text(&format!("/{phonemes}/"), true)
        .unwrap();
    assert_eq!(spoken.len(), inspections.len());
    for (heard, written) in spoken.iter().zip(&inspections) {
        assert_eq!(heard.analysis, written.analysis);
    }

    let bad_input = "Mi gov “Hi! 🙂”. Mi zorf.";
    let error = language.inspect_text(bad_input, false).unwrap_err();
    assert_eq!(&bad_input[error.span().unwrap()], "zorf");
}

#[test]
fn text_resolves_previous_roles_and_repairs() {
    let language = Language::standard().unwrap();
    let input = concat!(
        "Na Vera-Petrova vedi na Niko-Rossi. ",
        "Tara don hleb ela. ",
        "Ela bibe voda. ",
        "Kor ela edi hleb. ",
        "Klar ela rabot. ",
        "Ret."
    );
    let results = language.inspect_text(input, false).unwrap();
    let expected = [
        "Vera Petrova sees Niko Rossi.",
        "Niko Rossi gives bread to Vera Petrova.",
        "Niko Rossi drinks water.",
        "Correction: Niko Rossi eats bread.",
        "To clarify, Niko Rossi works.",
        "I take that back.",
    ];
    assert_eq!(
        results
            .iter()
            .map(|result| result.analysis.english.as_str())
            .collect::<Vec<_>>(),
        expected
    );

    for (position, root, name, mention) in [
        (1, "tara", Some("Niko Rossi"), Some("Niko-Rossi")),
        (1, "ela", Some("Vera Petrova"), Some("Vera-Petrova")),
        (2, "ela", Some("Niko Rossi"), Some("Tara")),
        (3, "kor", None, None),
        (4, "klar", None, None),
        (5, "ret", None, None),
    ] {
        let word = results[position]
            .words
            .iter()
            .find(|word| word.root.as_deref() == Some(root))
            .unwrap();
        let reference = word.reference.as_ref().unwrap();
        let previous = &results[position - 1].analysis.written;
        let spelling = previous.encode_utf16().collect::<Vec<_>>();
        assert_eq!(reference.name.as_deref(), name);
        assert_eq!(
            String::from_utf16(&spelling[reference.target.start..reference.target.end]).unwrap(),
            mention.unwrap_or(previous)
        );
        assert!(
            !word.english.is_empty(),
            "the English should highlight the source word"
        );
    }
    let prefixed = language
        .inspect_text(&format!("Sal. {input}"), false)
        .unwrap();
    assert_eq!(
        prefixed[1..]
            .iter()
            .map(|result| result.analysis.english.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    assert!(
        prefixed[2]
            .words
            .iter()
            .map(|word| word.reference.clone())
            .eq(results[1]
                .words
                .iter()
                .map(|word| word.reference.clone().map(|mut reference| {
                    reference.sentence += 1;
                    reference
                })))
    );

    let phonemes = results
        .iter()
        .map(|part| part.analysis.pronunciation.as_str())
        .collect::<Vec<_>>()
        .join(" du ");
    let spoken = language.inspect_text(&phonemes, true).unwrap();
    assert_eq!(spoken.len(), results.len());
    for (heard, written) in spoken.iter().zip(&results) {
        assert_eq!(heard.analysis, written.analysis);
        assert!(
            heard
                .words
                .iter()
                .map(|word| &word.reference)
                .eq(written.words.iter().map(|word| &word.reference))
        );
    }
}

#[test]
fn contradictory_assertions_report_both_claims() {
    let language = Language::standard().unwrap();
    for (source, claims) in [
        (
            "Mi ne amori tu va mi amori tu forte.",
            ["Mi ne amori tu", "mi amori tu forte"],
        ),
        (
            "Mi amori tu 0.6 va mi ne amori tu eni.",
            ["Mi amori tu 0.6", "mi ne amori tu eni"],
        ),
        (
            "Mi ne amori tu va mi amori tu.",
            ["Mi ne amori tu", "mi amori tu"],
        ),
        (
            "Mi amori tu eni va tu mov va mi ne amori tu.",
            ["Mi amori tu eni", "mi ne amori tu"],
        ),
        (
            "Mi ne amori tu va ki tu mov va mi amori tu ku.",
            ["Mi ne amori tu", "mi amori tu"],
        ),
        (
            "Ki mi ne amori tu ku va mi amori tu.",
            ["Ki mi ne amori tu ku", "mi amori tu"],
        ),
    ] {
        let error = language.analyze(source).unwrap_err();
        let guidance = error.guidance().unwrap();
        assert_eq!(guidance.title, "Conflicting claims");
        assert_eq!(
            error
                .related_spans()
                .iter()
                .map(|span| &source[span.clone()])
                .collect::<Vec<_>>(),
            claims
        );
    }

    for source in [
        "Mi ne amori tu zo mi amori tu.",
        "Kes mi ne amori tu va mi amori tu?",
        "Ne ki mi ne amori tu va mi amori tu ku.",
        "Mi ne amori tu moder va mi amori tu forte.",
        "Mi ne amori tu va mi amori na Vera forte.",
        "Mi ne amori tu va mi bel ki mi amori tu forte ku.",
        "Mi ne amori tu aro 2020-01-01 va mi amori tu aro 2020-01-02.",
        "Mi gov “Mi ne amori tu va mi amori tu.”.",
    ] {
        round_trip(&language, source);
    }
}

#[test]
fn contradiction_checks_use_resolved_discourse_referents() {
    let language = Language::standard().unwrap();
    for source in [
        "Na Vera rabot. Ela viv va na Vera ne viv.",
        "Mi vedi na Vera. Tara viv va na Vera ne viv.",
        "Na Vera vedi na Niko. Ela vedi tara va na Vera ne vedi na Niko.",
        "Na Vera rabot. Ela amori tu va na Vera ne amori tu eni.",
        "Mu na Vera per ki ref vedi mi ku. Ref na Vera rabot. Ela viv va ref na Vera ne viv.",
    ] {
        let spoken = source
            .trim_end_matches('.')
            .replace(". ", " du ")
            .to_ascii_lowercase();
        let phonemes = language.alphabet().pronounce(&spoken).unwrap();
        for error in [
            language.inspect_text(source, false).unwrap_err(),
            language.inspect_text(&phonemes, true).unwrap_err(),
        ] {
            assert!(
                error.detail().contains("asserts a claim and its negation"),
                "{source}: {error}"
            );
            assert_eq!(error.related_spans().len(), 2);
        }
    }
    document_round_trip(
        &language,
        "Mu na Vera per ki ref vedi mi ku. Ref na Vera rabot. Ela viv va na Vera ne viv.",
    );
    document_round_trip(&language, "Na Vera rabot. Ela viv va na Niko ne viv.");
}

#[test]
fn opposite_claims_at_one_instant_are_contradictory() {
    let language = Language::standard().unwrap();
    for source in [
        "Mi rabot aro nau va mi ne rabot aro nau.",
        "Mi rabot aro nau va ne ki mi rabot aro nau ku.",
        "Mi rabot aro 29 fevral 2028 at 8:30 utu va mi ne rabot aro 29 fevral 2028 at 9:30 utu+1.",
        "Mi rabot aro doman at 8:30 utu va mi ne rabot aro doman at 8:30 utu.",
    ] {
        let error = language.analyze(source).unwrap_err();
        assert!(
            error.detail().contains("asserts a claim and its negation"),
            "{source}: {error}"
        );
        assert_eq!(error.related_spans().len(), 2);
    }
    let error = language
        .analyze_spoken("mi ˈrabot ˈaro nau va mi ne ˈrabot ˈaro nau")
        .unwrap_err();
    assert!(error.detail().contains("asserts a claim and its negation"));

    for source in [
        "Mi rabot aro doman va mi ne rabot aro doman.",
        "Mi rabot aro doman at 8:30 til 9:15 utu va mi ne rabot aro doman at 8:30 til 9:15 utu.",
        "Mi rabot aro doman at 8:30 va mi ne rabot aro doman at 8:30.",
        "Mi rabot aro nau va mi ne rabot aro doman.",
        "Mi rabot aro nau va ne ki mi ne rabot aro nau ku.",
    ] {
        round_trip(&language, source);
    }
}

#[test]
fn direct_probability_assignments_share_the_utterance_model() {
    let language = Language::standard().unwrap();
    let source = "Mi viv prob 0.6 va mi viv prob 0.4.";
    let error = language.analyze(source).unwrap_err();
    assert!(
        error
            .detail()
            .contains("gives different probabilities to the same claim")
    );
    assert_eq!(error.related_spans().len(), 2);

    let spoken = "mi viv prob nul dot siks va mi viv prob nul dot kvar";
    let error = language.analyze_spoken(spoken).unwrap_err();
    assert!(
        error
            .detail()
            .contains("gives different probabilities to the same claim")
    );

    for source in [
        "Mi viv prob 0.6 va mi viv prob 0.60.",
        "Mi viv prob 0.6 va tu viv prob 0.4.",
        "Mi viv prob 0.6 va ne ki mi viv prob 0.4 ku.",
        "Mi viv prob 0.6 zo mi viv prob 0.4.",
        "Mi viv prob 1 va mi ne viv.",
    ] {
        round_trip(&language, source);
    }

    let (written, _) = document_round_trip(&language, "Mi viv prob 0.6. Mi viv prob 0.4.");
    assert_eq!(written.len(), 2);
}

#[test]
fn contradiction_checks_which_quantifier_binds_a_reference() {
    let language = Language::standard().unwrap();
    for (assertion, denial) in [
        (
            "Ra na Vero per ki ref viv ku",
            "ne ra na Niko per ki ref na Niko viv ku",
        ),
        ("Ra na Vero ki ref viv ku", "ne ra ki ref viv ku"),
        (
            "Ra na Vero per ki mu na Niko per ki ref na Vero vedi ref ku ku",
            "ne ra na Lira per ki mu na Sara per ki ref na Lira vedi ref na Sara ku ku",
        ),
        (
            "Mu na Vera temp ki mi rabot aro ref ku",
            "ne mu na Niko temp ki mi rabot aro ref na Niko ku",
        ),
    ] {
        let source = format!("{assertion} va {denial}");
        let spoken = language.alphabet().pronounce(&source).unwrap();
        for error in [
            language.analyze(&source).unwrap_err(),
            language.analyze_spoken(&spoken).unwrap_err(),
        ] {
            assert_eq!(
                error.guidance().unwrap().title,
                "Conflicting claims",
                "{source}"
            );
            assert_eq!(error.related_spans().len(), 2);
        }
    }
    for source in [
        concat!(
            "Ra na Vero per ki mu na Niko per ki ref na Vero vedi ref ku ku va ",
            "ne ra na Lira per ki mu na Sara per ki ref na Sara vedi ref ku ku."
        ),
        "Ra na Vero per ki ref viv ku va ne ra na Niko anim ki ref viv ku.",
        "Na Vera viv va na Niko ne viv.",
    ] {
        round_trip(&language, source);
    }
}

#[test]
fn inspection_tracks_explicit_arguments_in_grammar_order() {
    let language = Language::standard().unwrap();
    let nested = "Ki mi vedi tu zo tu audi mi ku va mi viv.";
    let negation = "Mi ne amori tu.";
    for (source, root, expected) in [
        (
            nested,
            "va",
            &["Ki mi vedi tu zo tu audi mi ku", "mi viv"][..],
        ),
        (nested, "zo", &["mi vedi tu", "tu audi mi"]),
        (negation, "ne", &["Mi amori tu"]),
        (negation, "amori", &["Mi", "tu"]),
        ("Mi don hleb tu.", "don", &["Mi", "hleb", "tu"]),
        ("Kes tu vedi mi?", "kes", &["tu vedi mi"]),
        ("Mi viv.", "viv", &["Mi"]),
    ] {
        let result = language.inspect(source, false).unwrap();
        let word = result
            .words
            .iter()
            .find(|word| word.root.as_deref() == Some(root))
            .unwrap();
        let actual = word
            .operands
            .as_ref()
            .unwrap()
            .iter()
            .map(|operand| {
                operand
                    .iter()
                    .map(|&index| result.words[index].surface.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{source} / {root}");
    }

    let result = language.inspect(nested, false).unwrap();
    let conjunction = result
        .words
        .iter()
        .find(|word| word.surface == "va")
        .unwrap();
    let english = result.analysis.english.encode_utf16().collect::<Vec<_>>();
    let [range] = conjunction.english.as_slice() else {
        panic!("Only the conjunction should belong to `va`");
    };
    assert_eq!(
        String::from_utf16(&english[range.start..range.end]).unwrap(),
        "and"
    );
}

#[test]
fn an_explicit_topic_can_choose_a_name_from_a_compound_sentence() {
    let language = Language::standard().unwrap();
    let source = "Na Niko top ki na Vera viv va na Niko mov ku. Ela rabot.";
    let result = language.inspect_text(source, false).unwrap();
    assert_eq!(result[1].analysis.english, "Niko works.");
}

#[test]
fn topic_and_focus_require_a_matching_value_in_the_clause() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        (
            "Na Vera vedi na Niko. Na Vera top ela rabot. Ela mov.",
            "Vera moves.",
        ),
        (
            "Na Vera vedi na Niko. Tara top na Niko rabot. Ela mov.",
            "Niko moves.",
        ),
        ("Na Niko fok na Vera vedi na Niko. Ela mov.", "Vera moves."),
        (
            "Na Niko top na Vera vedi na Niko kare mi viv. Ela mov.",
            "Niko moves.",
        ),
        (
            "Mu na Vera per ki ref vedi mi ku. Ref na Vera rabot. Ela top ref na Vera mov. Ela rabot.",
            "Vera works.",
        ),
    ] {
        let (written, _) = document_round_trip(&language, source);
        assert_eq!(written.last().unwrap().analysis.english, expected);
    }

    for sentence in [
        "Na Vera top mi viv",
        "Na Vera fok mi viv",
        "Na Vera top mu na Vera per ki ref viv ku",
        "Na Vera top mi viv kare mi rabot",
        "Ki mi vedi vak ku top mi vedi vak",
    ] {
        let phonemes = language
            .alphabet()
            .pronounce(&sentence.to_ascii_lowercase())
            .unwrap();
        for error in [
            language.analyze(sentence).unwrap_err(),
            language.analyze_spoken(&phonemes).unwrap_err(),
        ] {
            assert!(
                error.detail().contains("needs a value that also appears"),
                "{sentence}: {error}"
            );
        }
    }
    let error = language
        .inspect_text(
            "Mu na Vera per ki ref vedi mi ku. Ref na Vera rabot. Ela top na Vera mov.",
            false,
        )
        .unwrap_err();
    assert!(error.detail().contains("needs a value that also appears"));
}

#[test]
fn set_identity_is_independent_of_member_order() {
    let language = Language::standard().unwrap();
    for source in [
        "Ki na Vera set na Niko ku fok mi vedi ki na Niko set na Vera ku.",
        "Ki ki na Vera set na Niko ku set na Kasa ku fok mi vedi ki na Kasa set ki na Niko set na Vera ku ku.",
    ] {
        round_trip(&language, source);
    }

    let source = "Mi vedi ki na Vera set na Niko ku va mi ne vedi ki na Niko set na Vera ku";
    let phonemes = language
        .alphabet()
        .pronounce(&source.to_ascii_lowercase())
        .unwrap();
    for error in [
        language.analyze(source).unwrap_err(),
        language.analyze_spoken(&phonemes).unwrap_err(),
    ] {
        assert!(
            error.detail().contains("asserts a claim and its negation"),
            "{error}"
        );
    }

    let error = language
        .inspect_text(
            "Na Vera rabot. Mi vedi ki ela set na Niko ku va mi ne vedi ki na Niko set na Vera ku.",
            false,
        )
        .unwrap_err();
    assert!(
        error.detail().contains("asserts a claim and its negation"),
        "{error}"
    );

    let different = "Mi vedi ki ki na Vera set na Niko ku set na Kasa ku va mi ne vedi ki na Vera set ki na Niko set na Kasa ku ku.";
    round_trip(&language, different);
}

#[test]
fn a_conjunction_keeps_a_shared_named_subject_as_its_topic() {
    let language = Language::standard().unwrap();
    for (source, index) in [
        ("Na Vera vedi na Niko va rabot. Ela mov.", 0),
        (
            "Na Vera rabot va ki na Vera bibe voda va vedi na Niko ku. Ela mov.",
            0,
        ),
        (
            "Na Vera rabot. Ela vedi na Niko va na Vera rabot. Ela mov.",
            1,
        ),
    ] {
        let (written, spoken) = document_round_trip(&language, source);
        for text in [written, spoken] {
            let result = text.last().unwrap();
            assert_eq!(result.analysis.english, "Vera moves.");
            let reference = result.words[0].reference.as_ref().unwrap();
            assert_eq!(reference.sentence, index);
            assert_eq!(reference.name.as_deref(), Some("Vera"));
            let target = text[index]
                .analysis
                .written
                .encode_utf16()
                .collect::<Vec<_>>();
            let selected =
                String::from_utf16(&target[reference.target.start..reference.target.end]).unwrap();
            assert!(selected == "Vera" || selected == "Ela", "{selected}");
        }
    }
    for source in [
        "Na Vera vedi na Niko va mi rabot. Ela mov.",
        "Na Vera vedi na Niko zo na Vera rabot. Ela mov.",
        "Mu na Vera per ki ref vedi mi ku. Ref na Vera rabot va na Vera mov. Ela mov.",
    ] {
        let error = language.inspect_text(source, false).unwrap_err();
        assert!(
            error.detail().contains("needs a named topic"),
            "{source}: {error}"
        );
    }
}

#[test]
fn assertive_wrappers_preserve_discourse_introductions() {
    let language = Language::standard().unwrap();
    for source in [
        "Mi top mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.",
        "Mi fok mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.",
        "Ver ki mu na Neri per ki ref vedi mi ku ku. Ref na Neri rabot.",
        "Mu na Vera per ki ref viv ku. Kor mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.",
        "Mi vedi tu. Klar mu na Neri per ki ref vedi mi ku. Ref na Neri rabot.",
    ] {
        let (written, spoken) = document_round_trip(&language, source);
        for document in [written, spoken] {
            let last = document.last().unwrap();
            assert_eq!(last.analysis.english, "Neri works.");
            let target = last
                .words
                .iter()
                .find_map(|word| word.reference.as_ref())
                .unwrap();
            assert_eq!(target.sentence, document.len() - 2);
            assert_eq!(target.name.as_deref(), Some("Neri"));
        }
    }

    let error = language.inspect_text(
        "Mu na Vera per ki ref viv ku. Kor mu na Neri per ki ref vedi mi ku. Ref na Vera rabot.",
        false,
    ).unwrap_err();
    assert!(error.detail().contains("was withdrawn"), "{error}");

    let error = language
        .inspect_text(
            "Fal ki mu na Neri per ki ref vedi mi ku ku. Ref na Neri rabot.",
            false,
        )
        .unwrap_err();
    assert!(
        error.detail().contains("No visible quantifier binds"),
        "{error}"
    );

    for source in [
        "Fal na Vera viv. Ela rabot.",
        "Ver na Vera viv va rabot. Ela mov.",
    ] {
        let (written, _) = document_round_trip(&language, source);
        let expected = if source.starts_with("Fal") {
            "Vera works."
        } else {
            "Vera moves."
        };
        assert_eq!(written[1].analysis.english, expected);
    }
}

#[test]
fn short_answers_refer_to_the_immediately_preceding_yes_or_no_question() {
    let language = Language::standard().unwrap();
    for (question, answer) in [
        ("Kes tu ne rabot?", "Yesa."),
        ("Kes tu audi mi kare mi gov “pruve”?", "Neyt."),
        (
            "Kes tu asker ki kes kesi rabot ku?",
            "Yesa kare mi audi tu.",
        ),
    ] {
        let (written, _) = document_round_trip(&language, &format!("Sal. {question} {answer}"));
        let reference = written[2].words[0].reference.as_ref().unwrap();
        assert_eq!(reference.sentence, 1);
        assert_eq!(reference.name, None);
        assert_eq!(reference.target.start, 0);
        assert_eq!(
            reference.target.end,
            written[1].analysis.written.encode_utf16().count()
        );
    }
    for source in [
        "Tu rabot. Yesa.",
        "Kes kesi rabot? Neyt.",
        "Kes tu vedi kesi? Yesa.",
        "Mi asker ki kes tu rabot ku. Neyt.",
        "Kes tu rabot? Sal. Yesa.",
        "Kes tu rabot? Yesa. Neyt.",
    ] {
        let error = language.inspect_text(source, false).unwrap_err();
        assert!(
            error.to_string().contains("yes-or-no question"),
            "{source} {error}"
        );
    }
}

#[test]
fn relative_references_require_a_clear_previous_target() {
    let language = Language::standard().unwrap();
    for standalone in [
        "Tara rabot.",
        "Ela viv.",
        "Kor mi viv.",
        "Klar tu mov.",
        "Ret.",
        "Yesa.",
        "Neyt.",
        "Na Vera vedi tara.",
    ] {
        let phonemes = language
            .alphabet()
            .pronounce(standalone.trim_end_matches('.'))
            .unwrap();
        for error in [
            language.analyze(standalone).unwrap_err(),
            language.analyze_spoken(&phonemes).unwrap_err(),
            language.inspect_text(standalone, false).unwrap_err(),
        ] {
            assert!(
                error.to_string().contains("needs a preceding sentence"),
                "{standalone}: {error}"
            );
        }
    }
    for (input, message) in [
        ("Ela viv. Na Vera rabot.", "needs a preceding sentence"),
        (
            "Na Vera viv. Tara rabot.",
            "needs a single named counterpart",
        ),
        (
            "Na Vera don na Buku na Niko. Tara rabot.",
            "needs a single named counterpart",
        ),
        ("Mi gov “na Vera”. Ela rabot.", "needs a named topic"),
        (
            "Na Vera viv va na Niko mov. Ela rabot.",
            "needs a named topic",
        ),
        ("Na Vera viv. Ref rabot.", "needs an explicit binder"),
        ("Kor mi viv. Tu mov.", "needs a preceding sentence"),
        (
            "Sal. Kor mi viv.",
            "needs a statement in the preceding sentence",
        ),
        (
            "Kes na Vera rabot? Ret.",
            "needs a statement in the preceding sentence",
        ),
        (
            "Da tu mov! Klar mi viv.",
            "needs a statement in the preceding sentence",
        ),
        (
            "Mi viv. Ret. Ret.",
            "needs a statement in the preceding sentence",
        ),
    ] {
        let error = language.inspect_text(input, false).unwrap_err();
        assert!(error.to_string().contains(message), "{input}: {error}");
    }

    let error = language
        .inspect_text("Pre mi poluts jaloba na Vera. Pre mi zvonit tara.", false)
        .unwrap_err();
    assert!(
        error
            .guidance()
            .unwrap()
            .help
            .contains("An unnamed object also counts")
    );

    let mut discourse = language.discourse();
    discourse.analyze("Na Vera viv.").unwrap();
    assert!(discourse.analyze("Tara rabot.").is_err());
    assert_eq!(
        discourse.analyze("Ela mov.").unwrap().english,
        "Vera moves."
    );
}

#[test]
fn discourse_references_preserve_the_exact_target_in_both_forms() {
    let language = Language::standard().unwrap();
    let source =
        "Mu na Neri per ki ref skrib “📍” ku. Na Vera vedi na Niko. Sal. Ref na Neri vedi tara.";
    let (written, spoken) = document_round_trip(&language, source);
    for text in [written, spoken] {
        assert_eq!(text[3].analysis.english, "Neri sees Niko.");
        for (root, sentence, target) in [("ref", 0, "Neri"), ("tara", 1, "Niko")] {
            let reference = text[3]
                .words
                .iter()
                .find(|word| word.root.as_deref() == Some(root))
                .and_then(|word| word.reference.as_ref())
                .unwrap();
            assert_eq!(reference.sentence, sentence);
            assert_eq!(reference.name.as_deref(), Some(target));
            let units = text[sentence]
                .analysis
                .written
                .encode_utf16()
                .collect::<Vec<_>>();
            assert_eq!(
                String::from_utf16(&units[reference.target.start..reference.target.end]).unwrap(),
                target
            );
        }
    }
}

#[test]
fn only_asserted_entity_introductions_export_a_discourse_label() {
    let language = Language::standard().unwrap();
    for input in [
        "Ne mu na Neri per ki ref vedi mi ku.",
        "Kes mu na Neri per ki ref vedi mi ku?",
        "Mu na Neri per ki ref vedi mi ku zo mi rabot.",
        "Ra na Neri per ki ref vedi mi ku.",
        "Mu na Neri temp ki mi rabot aro ref ku.",
    ] {
        let error = language
            .inspect_text(&format!("{input} Ref na Neri rabot."), false)
            .unwrap_err();
        assert!(
            error.to_string().contains("No visible quantifier"),
            "{input}: {error}"
        );
    }
    let mut discourse = language.discourse();
    discourse
        .analyze("Mu na Neri per ki ref vedi mi ku.")
        .unwrap();
    discourse.analyze("Na Vera vedi na Niko.").unwrap();
    assert!(
        discourse
            .analyze("Mu na Neri per ki ref rabot ku.")
            .is_err()
    );
    assert_eq!(
        discourse.analyze("Ref na Neri vedi tara.").unwrap().english,
        "Neri sees Niko."
    );
    assert!(
        language
            .inspect_text("Na Vera vedi na Niko. Sal. Ret.", false)
            .is_err()
    );
}

#[test]
fn withdrawing_a_claim_withdraws_its_witness_in_written_and_spoken_text() {
    let language = Language::standard().unwrap();
    let introduction = "Mu na Neri per ki ref vedi mi ku.";
    for repair in ["Ret.", "Kor mi viv.", "Ret kare mi ne bel ki tu viv ku."] {
        let passage = format!("{introduction} {repair}");
        let (written, _) = document_round_trip(&language, &passage);
        let phonemes = written
            .iter()
            .map(|part| part.analysis.pronunciation.as_str())
            .collect::<Vec<_>>()
            .join(" du ");
        let reference = language.alphabet().pronounce("Ref na Neri rabot").unwrap();
        for error in [
            language
                .inspect_text(&format!("{passage} Ref na Neri rabot."), false)
                .unwrap_err(),
            language
                .inspect_text(&format!("{phonemes} du {reference}"), true)
                .unwrap_err(),
        ] {
            assert!(
                error.detail().contains("introducing `neri` was withdrawn"),
                "{error}"
            );
        }
    }

    let mut discourse = language.discourse();
    discourse.analyze(introduction).unwrap();
    let failed_repair = discourse.analyze("Kor ref na Neri rabot.").unwrap_err();
    assert!(failed_repair.detail().contains("This repair depends on"));
    discourse.analyze("Klar ref na Neri rabot.").unwrap();
    discourse.analyze("Ret.").unwrap();
    assert_eq!(
        discourse.analyze("Ref na Neri mov.").unwrap().english,
        "Neri moves."
    );

    let mut discourse = language.discourse();
    discourse.analyze(introduction).unwrap();
    discourse
        .analyze("Mu na Lira per ki ref audi mi ku.")
        .unwrap();
    discourse.analyze("Ret.").unwrap();
    assert!(discourse.analyze("Ref na Lira mov.").is_err());
    assert!(discourse.analyze("Mu na Lira per ki ref mov ku.").is_err());
    assert_eq!(
        discourse.analyze("Ref na Neri mov.").unwrap().english,
        "Neri moves."
    );
}

#[test]
fn inspection_preserves_ranges_and_letter_details_across_corpus() {
    let language = Language::standard().unwrap();
    for row in rows(ROOTS).chain(rows(DIALOGUES)) {
        let source = row.split('\t').nth(1).unwrap();
        let (inspections, pronunciations) = document_round_trip(&language, source);
        for (inspection, spoken) in inspections.into_iter().zip(pronunciations) {
            assert_eq!(spoken.words.len(), inspection.words.len());
            let written = inspection
                .analysis
                .written
                .encode_utf16()
                .collect::<Vec<_>>();
            let english = inspection
                .analysis
                .english
                .encode_utf16()
                .collect::<Vec<_>>();
            let translation_ranges = inspection
                .words
                .iter()
                .flat_map(|word| word.english.iter().map(|range| (range.start, range.end)))
                .collect::<BTreeSet<_>>();
            let mut translation_end = 0;
            for (start, end) in translation_ranges {
                assert!(
                    start >= translation_end,
                    "overlapping translation spans in {source}"
                );
                translation_end = end;
            }
            let mut end = 0;
            for (word, spoken_word) in inspection.words.iter().zip(&spoken.words) {
                assert!(word.written.start >= end, "{source}: {word:?}");
                end = word.written.end;
                assert_eq!(
                    String::from_utf16(&written[word.written.start..end]).unwrap(),
                    word.surface
                );
                assert_eq!(word.english, spoken_word.english);
                for span in &word.english {
                    assert!(
                        span.start < span.end
                            && String::from_utf16(&english[span.start..span.end]).is_ok()
                    );
                }
            }
        }
    }
    let inspection = language.inspect("Mi vedi na Ki.", false).unwrap();
    assert_eq!(inspection.words.last().unwrap().gloss, "Proper name");
    let word = &inspection.words[1];
    assert_eq!(word.root.as_deref(), Some("vedi"));
    assert_eq!(
        word.letters
            .iter()
            .map(|letter| letter.symbol)
            .collect::<String>(),
        "vedi"
    );
    assert_eq!(
        word.syllables
            .iter()
            .map(|part| (part.spelling.as_str(), part.stressed))
            .collect::<Vec<_>>(),
        vec![("ve", true), ("di", false)]
    );
}

#[test]
fn relative_days_round_trip_as_offsets() {
    let language = Language::standard().unwrap();
    for (root, entry) in language.words() {
        if let Some(days) = entry.grammar.day_offset {
            assert_eq!(
                round_trip(&language, root),
                Meaning::RelativeTime {
                    days,
                    clock: None,
                    offset_minutes: None,
                }
            );
        }
    }
}
