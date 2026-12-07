use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::phrase::Owner;
use super::{Analysis, Error, Form, Kind, Language, Marker, Meaning, spelling};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RelativeTarget {
    Topic,
    Other,
    Statement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TextReference {
    pub name: Option<String>,
}

#[derive(Default)]
struct Participants {
    topic: Option<String>,
    other: Option<String>,
}

struct SentenceContext {
    participants: Participants,
    is_statement: bool,
}

/// Resolves explicit references across expressions in the order they are analyzed.
pub struct Discourse<'a> {
    language: &'a Language,
    previous: Option<SentenceContext>,
}

impl<'a> Discourse<'a> {
    pub(super) fn new(language: &'a Language) -> Self {
        Self {
            language,
            previous: None,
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
        meaning: &Meaning,
    ) -> Result<HashMap<Owner, TextReference>, Error> {
        let mut references = HashMap::new();
        self.visit(meaning, &mut references)?;
        self.previous = Some(SentenceContext {
            participants: self.participants(meaning, &references),
            is_statement: self.is_statement(meaning),
        });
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
                Form::Utterance => matches!(word.relative_to, Some(RelativeTarget::Statement)),
                _ => false,
            }
    }

    fn visit(
        &self,
        node: &Meaning,
        references: &mut HashMap<Owner, TextReference>,
    ) -> Result<(), Error> {
        let Meaning::Word { root, arguments } = node else {
            return Ok(());
        };
        if let Some(target) = self.language.word(root).relative_to {
            let previous = self
                .previous
                .as_ref()
                .ok_or_else(|| Error::new(format!("`{root}` needs a preceding sentence.")))?;
            let participants = &previous.participants;
            let name = match target {
                RelativeTarget::Statement if previous.is_statement => None,
                RelativeTarget::Statement => {
                    return Err(Error::new(format!(
                        "`{root}` needs a statement in the preceding sentence."
                    )));
                }
                RelativeTarget::Topic => Some(participants.topic.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a named topic in the preceding sentence. Use a name or set the topic with `top`."))
                })?),
                RelativeTarget::Other => Some(participants.other.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a single named counterpart in the preceding sentence. Use a name here."))
                })?),
            };
            references.insert(node.into(), TextReference { name });
        }
        for argument in arguments {
            self.visit(argument, references)?;
        }
        Ok(())
    }

    fn participants(
        &self,
        node: &Meaning,
        references: &HashMap<Owner, TextReference>,
    ) -> Participants {
        let Meaning::Word { root, arguments } = node else {
            return Participants::default();
        };
        let word = self.language.word(root);
        if word.marker == Some(Marker::Topic) {
            return Participants {
                topic: named_entity(&arguments[0], references),
                other: None,
            };
        }
        if matches!(word.marker, Some(Marker::Negation | Marker::TimeAnchor))
            || word.form == Form::Utterance && Kind::Proposition.accepts(word.takes[0])
        {
            return self.participants(&arguments[0], references);
        }
        if word.form != Form::Frame || !Kind::Proposition.accepts(word.result) {
            return Participants::default();
        }

        let topic = named_entity(&arguments[0], references);
        let mut counterparts = arguments[1..]
            .iter()
            .zip(&word.takes[1..])
            .filter_map(|(argument, kind)| (*kind == Kind::Entity).then_some(argument));
        let other = counterparts
            .next()
            .filter(|_| counterparts.next().is_none())
            .and_then(|argument| named_entity(argument, references));

        Participants { topic, other }
    }
}

fn named_entity(node: &Meaning, references: &HashMap<Owner, TextReference>) -> Option<String> {
    if let Meaning::Name { name } = node {
        Some(spelling::format_name(name, " "))
    } else {
        references
            .get(&node.into())
            .and_then(|reference| reference.name.clone())
    }
}
