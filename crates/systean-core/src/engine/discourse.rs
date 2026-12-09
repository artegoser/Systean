use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::phrase::{Owner, Phrase};
use super::{Analysis, Error, Form, Kind, Language, Marker, Meaning, TextRange, spelling};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RelativeTarget {
    Topic,
    Other,
    Statement,
    Retraction,
    Replacement,
}

impl RelativeTarget {
    pub(super) fn refers_to_statement(self) -> bool {
        matches!(self, Self::Statement | Self::Retraction | Self::Replacement)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TextReference {
    pub name: Option<String>,
    /// Zero-based index of the sentence containing the target.
    pub sentence: usize,
    /// UTF-16 range in the canonical spelling of the target sentence.
    pub target: TextRange,
}

#[derive(Clone, Default)]
struct Participants {
    topic: Option<TextReference>,
    other: Option<TextReference>,
}

struct SentenceContext {
    participants: Participants,
    statement: Option<TextReference>,
}

/// Resolves explicit references across expressions in the order they are analyzed.
pub struct Discourse<'a> {
    language: &'a Language,
    previous: Option<SentenceContext>,
    labels: HashMap<String, TextReference>,
    withdrawn: HashSet<usize>,
    sentence: usize,
}

impl<'a> Discourse<'a> {
    pub(super) fn new(language: &'a Language) -> Self {
        Self {
            language,
            previous: None,
            labels: HashMap::new(),
            withdrawn: HashSet::new(),
            sentence: 0,
        }
    }

    pub fn analyze(&mut self, source: &str) -> Result<Analysis, Error> {
        let tokens = spelling::tokenize(self.language, source, false)?;
        Ok(self
            .language
            .project(&tokens, false, false, Some(self))?
            .analysis)
    }

    pub(super) fn resolve(
        &mut self,
        parsed: &super::parser::Parsed,
        written: &Phrase,
    ) -> Result<HashMap<Owner, TextReference>, Error> {
        let meaning = &parsed.meaning;
        let mut references = HashMap::new();
        let withdrawn = match self.utterance_head(meaning) {
            Meaning::Word { root, .. }
                if matches!(
                    self.language.word(root).relative_to,
                    Some(RelativeTarget::Retraction | RelativeTarget::Replacement)
                ) =>
            {
                self.previous
                    .as_ref()
                    .and_then(|context| context.statement.as_ref())
                    .map(|statement| statement.sentence)
            }
            _ => None,
        };
        self.visit(meaning, withdrawn, &mut references)?;
        self.language.check_conflicting_claims(parsed)?;
        if self.language.has_marker(meaning, Marker::Existential)
            && let Meaning::Word { arguments, .. } = meaning
            && let Some(
                binding @ Meaning::Binding {
                    name, restriction, ..
                },
            ) = arguments.last()
            && restriction
                .as_ref()
                .is_none_or(|class| self.language.word(class).takes[0] == Kind::Entity)
        {
            if self.labels.contains_key(name) {
                return Err(Error::new(format!("The discourse label `{name}` already identifies a participant."))
                    .with_guidance("Label already in use", "Choose a fresh label for the new participant, or use the existing label with ref.", []));
            }
            let (label, _) = written
                .marks
                .iter()
                .filter(|(_, owner)| *owner == binding.into())
                .nth(1)
                .expect("a named quantifier renders its name marker and label");
            let target = TextRange::from_bytes(&written.text, label.clone())
                .expect("renderer produces character boundaries");
            self.labels.insert(
                name.clone(),
                TextReference {
                    name: Some(spelling::format_name(name, " ")),
                    sentence: self.sentence,
                    target,
                },
            );
        }
        let participants = if matches!(meaning, Meaning::Word { root, arguments }
            if arguments.is_empty()
            && self.language.word(root).result == Kind::Utterance
            && self.language.word(root).relative_to.is_none())
        {
            self.previous
                .as_ref()
                .map(|context| context.participants.clone())
                .unwrap_or_default()
        } else {
            self.participants(meaning, &references, written)
        };
        self.previous = Some(SentenceContext {
            participants,
            statement: self.is_statement(meaning).then(|| TextReference {
                name: None,
                sentence: self.sentence,
                target: TextRange {
                    start: 0,
                    end: written.text.encode_utf16().count(),
                },
            }),
        });
        self.withdrawn.extend(withdrawn);
        self.sentence += 1;
        Ok(references)
    }

    fn is_statement(&self, node: &Meaning) -> bool {
        let Meaning::Word { root, arguments } = node else {
            return false;
        };
        let word = self.language.word(root);
        Kind::Proposition.accepts(word.result)
            || match word.form {
                Form::UtteranceInfix if word.takes[0] == Kind::Utterance => {
                    self.is_statement(&arguments[0])
                }
                Form::UtteranceInfix => Kind::Proposition.accepts(word.takes[1]),
                Form::Utterance => word
                    .relative_to
                    .is_some_and(RelativeTarget::refers_to_statement),
                _ => false,
            }
    }

    fn utterance_head<'b>(&self, mut node: &'b Meaning) -> &'b Meaning {
        while let Meaning::Word { root, arguments } = node {
            let word = self.language.word(root);
            if word.form != Form::UtteranceInfix || word.takes[0] != Kind::Utterance {
                break;
            }
            node = &arguments[0];
        }
        node
    }

    fn visit(
        &self,
        node: &Meaning,
        withdrawn: Option<usize>,
        references: &mut HashMap<Owner, TextReference>,
    ) -> Result<(), Error> {
        if let Meaning::Binding { body, .. } = node {
            return self.visit(body, withdrawn, references);
        }
        if let Meaning::DiscourseReference { name } = node {
            let reference = self.labels.get(name).ok_or_else(|| {
                Error::new(format!("No visible quantifier binds the label `{name}`."))
                    .with_guidance("Unknown reference label",
                        "Introduce the participant with a named existential statement earlier in the text, or check the label's spelling.",
                        [])
            })?;
            if withdrawn == Some(reference.sentence) {
                return Err(Error::new(format!("This repair depends on `{name}`, introduced by the statement it would withdraw."))
                    .with_guidance("Reference depends on withdrawn claim",
                        "State the replacement directly, or use a label introduced by another statement.", []));
            }
            if self.withdrawn.contains(&reference.sentence) {
                return Err(Error::new(format!(
                    "The statement introducing `{name}` was withdrawn."
                ))
                .with_guidance(
                    "Reference was withdrawn",
                    "Introduce the participant in an assertion with a fresh label.",
                    [],
                ));
            }
            references.insert(node.into(), reference.clone());
            return Ok(());
        }
        let Meaning::Word { root, arguments } = node else {
            return Ok(());
        };
        if let Some(target) = self.language.word(root).relative_to {
            let previous = self.previous.as_ref().ok_or_else(|| {
                Error::new(format!("`{root}` needs a preceding sentence.")).with_guidance(
                    "Reference needs context",
                    format!("Add a sentence that establishes what {root} refers to."),
                    [],
                )
            })?;
            let participants = &previous.participants;
            let reference = match target {
                RelativeTarget::Statement | RelativeTarget::Retraction | RelativeTarget::Replacement => previous.statement.clone().ok_or_else(|| {
                    Error::new(format!(
                        "`{root}` needs a statement in the preceding sentence."
                    ))
                })?,
                RelativeTarget::Topic => participants.topic.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a named topic. Use a name or set the topic with `top`."))
                        .with_guidance(
                            "No named topic to refer to",
                            "Name the subject in the preceding sentence, or use the person's name here.",
                            [],
                        )
                })?,
                RelativeTarget::Other => participants.other.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a single named counterpart. Use a name here."))
                        .with_guidance(
                            "No single counterpart to refer to",
                            format!("The preceding clause must have one named participant besides its subject for {root} to work. Use the person's name here if you mean a particular participant."),
                            [],
                        )
                })?,
            };
            references.insert(node.into(), reference);
        }
        for argument in arguments {
            self.visit(argument, withdrawn, references)?;
        }
        Ok(())
    }

    fn participants(
        &self,
        node: &Meaning,
        references: &HashMap<Owner, TextReference>,
        written: &Phrase,
    ) -> Participants {
        let Meaning::Word { root, arguments } = node else {
            return Participants::default();
        };
        let word = self.language.word(root);
        if word.marker == Some(Marker::Topic) {
            return Participants {
                topic: named_entity(&arguments[0], references, written, self.sentence),
                other: None,
            };
        }
        if matches!(
            word.marker,
            Some(Marker::Negation | Marker::TimeAnchor | Marker::Past | Marker::Future)
        ) || word.form == Form::Utterance && Kind::Proposition.accepts(word.takes[0])
        {
            return self.participants(&arguments[0], references, written);
        }
        if word.form != Form::Frame || !Kind::Proposition.accepts(word.result) {
            return Participants::default();
        }

        let topic = named_entity(&arguments[0], references, written, self.sentence);
        let mut counterparts = arguments[1..]
            .iter()
            .zip(&word.takes[1..])
            .filter_map(|(argument, kind)| (*kind == Kind::Entity).then_some(argument));
        let other = counterparts
            .next()
            .filter(|_| counterparts.next().is_none())
            .and_then(|argument| named_entity(argument, references, written, self.sentence));

        Participants { topic, other }
    }
}

fn named_entity(
    node: &Meaning,
    references: &HashMap<Owner, TextReference>,
    written: &Phrase,
    sentence: usize,
) -> Option<TextReference> {
    let owner = node.into();
    let name = if let Meaning::Name { name } = node {
        Some(spelling::format_name(name, " "))
    } else {
        references
            .get(&owner)
            .and_then(|reference| reference.name.clone())
    }?;
    // The final mark on a named entity is the name itself, after its introducer.
    let (range, _) = written.marks.iter().rfind(|(_, mark)| *mark == owner)?;
    let target = TextRange::from_bytes(&written.text, range.clone())
        .expect("renderer produces character boundaries");
    Some(TextReference {
        name: Some(name),
        sentence,
        target,
    })
}
