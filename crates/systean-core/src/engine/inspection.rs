use std::collections::HashMap;
use std::ops::Range;

use serde::Serialize;

use super::discourse::ResolvedReference;
use super::phrase::{Owner, Phrase};
use super::{Analysis, Kind, Language, Letter, Marker, Meaning, TextReference};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TextRange {
    pub start: usize,
    pub end: usize,
}

impl TextRange {
    /// JavaScript strings use UTF-16 code units rather than UTF-8 bytes.
    pub fn from_bytes(text: &str, bytes: Range<usize>) -> Option<Self> {
        let start = text.get(..bytes.start)?.encode_utf16().count();
        let end = start + text.get(bytes)?.encode_utf16().count();
        Some(Self { start, end })
    }
}

#[derive(Debug, Serialize)]
pub struct Inspection {
    pub analysis: Analysis,
    pub words: Vec<InspectedWord>,
    pub source_range: Option<TextRange>,
}

#[derive(Debug, Serialize)]
pub struct InspectedWord {
    pub surface: String,
    pub written: TextRange,
    pub english: Vec<TextRange>,
    pub root: Option<String>,
    pub gloss: String,
    pub definition: String,
    pub role: String,
    pub kind: Option<Kind>,
    pub morphology: Vec<String>,
    pub letters: Vec<Letter>,
    pub syllables: Vec<Syllable>,
    pub pronunciation: Option<String>,
    pub reference: Option<TextReference>,
    /// Indices into the inspected words for each explicit argument, in grammar order.
    pub operands: Option<Vec<Vec<usize>>>,
}

#[derive(Debug, Serialize)]
pub struct Syllable {
    pub spelling: String,
    pub stressed: bool,
}

struct Position<'a> {
    node: &'a Meaning,
    argument: Option<(&'a str, usize, Kind)>,
    subtree: Range<usize>,
}

fn map_nodes<'a>(
    language: &'a Language,
    node: &'a Meaning,
    argument: Option<(&'a str, usize, Kind)>,
    positions: &mut HashMap<Owner, Position<'a>>,
) {
    let start = positions.len();
    positions.insert(
        node.into(),
        Position {
            node,
            argument,
            subtree: start..start + 1,
        },
    );
    if let Meaning::Word { root, arguments } = node {
        let word = language.word(root);
        for (index, (arg, &kind)) in arguments
            .iter()
            .zip(word.argument_kinds(arguments.len()))
            .enumerate()
        {
            let kind =
                if index == 1 && word.grammar.action_link && language.action_frame(arg).is_some() {
                    Kind::Proposition
                } else {
                    kind
                };
            map_nodes(language, arg, Some((root, index, kind)), positions);
        }
    }
    if let Meaning::TimeDescription { parts } = node {
        for part in parts {
            map_nodes(language, part, argument, positions);
        }
    }
    if let Meaning::Binding { body, .. } = node {
        map_nodes(language, body, argument, positions);
    }
    if let Meaning::ClassEntity {
        root,
        arguments,
        modifiers,
    } = node
    {
        for modifier in modifiers {
            map_nodes(language, modifier, None, positions);
        }
        for (index, arg) in arguments.iter().enumerate() {
            map_nodes(
                language,
                arg,
                Some((root, index + 1, Kind::Entity)),
                positions,
            );
        }
    }
    let end = positions.len();
    positions
        .get_mut(&node.into())
        .expect("mapped node")
        .subtree
        .end = end;
}

pub(super) fn words(
    language: &Language,
    meaning: &Meaning,
    written: &Phrase,
    english: &Phrase,
    references: &HashMap<Owner, ResolvedReference>,
) -> Vec<InspectedWord> {
    let mut positions = HashMap::new();
    map_nodes(language, meaning, None, &mut positions);
    let word_positions = written
        .marks
        .iter()
        .map(|(_, owner)| positions[owner].subtree.start)
        .collect::<Vec<_>>();
    let mut english_by_owner: HashMap<Owner, Vec<TextRange>> = HashMap::new();
    for (range, &owner) in english.marks.iter().map(|(range, owner)| (range, owner)) {
        english_by_owner.entry(owner).or_default().push(
            TextRange::from_bytes(&english.text, range.clone())
                .expect("renderer produces character boundaries"),
        );
    }
    let [open, close] = &language.syntax.group;
    let mut previous = None;
    written
        .marks
        .iter()
        .map(|(span, owner)| {
            let surface = &written.text[span.clone()];
            let position = &positions[owner];
            let is_name = matches!(position.node, Meaning::Name { .. });
            let is_named_mark = is_name || matches!(position.node,
                Meaning::Binding { .. } | Meaning::BoundReference { .. } | Meaning::DiscourseReference { .. }
                if surface.starts_with(char::is_uppercase) && span.start > 0);
            let scope = if !is_named_mark && surface.eq_ignore_ascii_case(open) {
                Some(true)
            } else if !is_named_mark && surface.eq_ignore_ascii_case(close) {
                Some(false)
            } else {
                None
            };
            let is_name_marker = is_name && previous != Some(*owner);
            previous = Some(*owner);
            let lexical_root = match position.node {
                Meaning::Word { root, .. } | Meaning::TimePart {root} | Meaning::Modifier {root} | Meaning::ClassEntity { root, .. } if scope.is_none() => {
                    Some(root.as_str())
                }
                Meaning::Name { .. } if is_name_marker => Some(language.marker(Marker::Name)),
                Meaning::BoundEntity
                | Meaning::BoundValue { .. }
                | Meaning::BoundReference { .. }
                | Meaning::DiscourseReference { .. } if scope.is_none() => {
                    Some(language.marker(Marker::Reference))
                }
                Meaning::Binding { restriction: Some(root), .. } if root == surface => Some(root.as_str()),
                Meaning::RelativeTime {
                    days, clock: None, ..
                } => language.relative_day(*days).map(|(root, _)| root),
                _ => None,
            };
            let (gloss, definition, kind) = match (scope, lexical_root, position.node) {
                (Some(start), _, _) => (
                    if start { "Open group" } else { "Close group" }.into(),
                    "Marks the boundary of a group and fixes its scope.".into(),
                    None,
                ),
                (_, Some(root), _) => {
                    let word = language.word(root);
                    let result = match position.node {
                        Meaning::BoundReference { kind, .. } | Meaning::BoundValue { kind } => *kind,
                        Meaning::BoundEntity | Meaning::DiscourseReference { .. } | Meaning::ClassEntity { .. } => Kind::Entity,
                        _ => word.grammar.result,
                    };
                    (
                        word.gloss.clone(),
                        word.definition.clone(),
                        Some(result),
                    )
                }
                (_, _, Meaning::Name { .. }) => (
                    "Proper name".into(),
                    "Identifies the named entity in this expression.".into(),
                    Some(Kind::Entity),
                ),
                (_, _, Meaning::Text { .. }) => (
                    "Quoted text".into(),
                    "Preserves the text inside the quotation.".into(),
                    Some(Kind::Text),
                ),
                (_, _, Meaning::Number { .. }) => (
                    "Exact number".into(),
                    "Gives the exact numeric value.".into(),
                    Some(Kind::Number),
                ),
                (
                    _,
                    _,
                    Meaning::Temporal { interval: true, .. } | Meaning::RelativeInterval { .. },
                ) => (
                    "Time interval".into(),
                    "Gives the starting instant and the exclusive ending instant.".into(),
                    Some(Kind::Interval),
                ),
                (_, _, Meaning::Temporal { .. } | Meaning::RelativeTime { .. }) => (
                    "Calendar value".into(),
                    "Gives the stated calendar day or time.".into(),
                    Some(Kind::Temporal),
                ),
                (_, _, Meaning::Binding { .. }) => (
                    "Quantifier label".into(),
                    "Names the variable introduced by this quantifier.".into(),
                    None,
                ),
                (_, _, Meaning::QuestionValue { kind }) => (
                    "Question slot".into(),
                    "Asks for the value that fills this position.".into(),
                    Some(*kind),
                ),
                _ => unreachable!("every written mark belongs to a word or literal"),
            };
            let role = if scope.is_some() {
                "Scope boundary".into()
            } else if matches!(position.node, Meaning::TimePart {..}) {
                "Time description".into()
            } else if matches!(position.node, Meaning::Modifier {..}) {
                "Noun modifier".into()
            } else if is_name_marker {
                "Introduces a name".into()
            } else if let Some((parent, index, kind)) = position.argument {
                format!("Argument {} of {parent} · {kind:?}", index + 1)
            } else {
                "Main expression".into()
            };
            let is_word = !matches!(
                position.node,
                Meaning::Text { .. }
                    | Meaning::Number { .. }
                    | Meaning::Temporal { .. }
                    | Meaning::RelativeTime { clock: Some(_), .. }
                    | Meaning::RelativeInterval { .. }
            );
            let morphology = if is_word {
                surface.split('-').map(str::to_owned).collect()
            } else {
                Vec::new()
            };
            let letters = if is_word {
                surface
                    .chars()
                    .filter_map(|ch| {
                        language
                            .alphabet
                            .letters
                            .iter()
                            .find(|letter| letter.symbol == ch.to_ascii_lowercase())
                    })
                    .cloned()
                    .collect()
            } else {
                Vec::new()
            };
            let syllables = if is_word {
                morphology
                    .iter()
                    .flat_map(|part| syllabify(language, part))
                    .collect()
            } else {
                Vec::new()
            };
            let pronunciation = if is_word {
                language
                    .alphabet
                    .transcribe_phrase(&surface.to_ascii_lowercase().replace('-', " "), false)
                    .ok()
            } else {
                None
            };
            let operands = match position.node {
                Meaning::Word { arguments, .. } | Meaning::ClassEntity { arguments, .. } if scope.is_none() && !arguments.is_empty() => {
                    Some(
                        arguments
                            .iter()
                            .map(|argument| {
                                let subtree = &positions[&argument.into()].subtree;
                                word_positions
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(word, position)| {
                                        subtree.contains(position).then_some(word)
                                    })
                                    .collect()
                            })
                            .collect(),
                    )
                }
                _ => None,
            };
            InspectedWord {
                surface: surface.into(),
                written: TextRange::from_bytes(&written.text, span.clone())
                    .expect("renderer produces character boundaries"),
                english: if scope.is_some() {
                    Vec::new()
                } else {
                    english_by_owner.get(owner).cloned().unwrap_or_default()
                },
                root: lexical_root.map(str::to_owned),
                gloss,
                definition,
                role,
                kind,
                morphology,
                letters,
                syllables,
                pronunciation,
                reference: if scope.is_none() {
                    references.get(owner).map(|reference| reference.target.clone())
                } else {
                    None
                },
                operands,
            }
        })
        .collect()
}

fn syllabify(language: &Language, word: &str) -> Vec<Syllable> {
    let vowels = word
        .char_indices()
        .filter_map(|(index, ch)| {
            language
                .alphabet
                .letters
                .iter()
                .any(|letter| letter.kind == "vowel" && letter.symbol == ch.to_ascii_lowercase())
                .then_some(index)
        })
        .collect::<Vec<_>>();
    if vowels.is_empty() {
        return Vec::new();
    }
    // The last consonant between nuclei begins the following syllable.
    let ends = vowels
        .windows(2)
        .map(|pair| {
            let [left, right] = [pair[0], pair[1]];
            if right == left + 1 { right } else { right - 1 }
        })
        .chain(std::iter::once(word.len()));
    let mut start = 0;
    ends.enumerate()
        .map(|(index, end)| {
            let spelling = word[start..end].to_owned();
            start = end;
            Syllable {
                spelling,
                stressed: index == 0,
            }
        })
        .collect()
}
