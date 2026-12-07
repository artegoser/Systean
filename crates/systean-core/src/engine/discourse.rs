use std::collections::HashMap;

use serde::Serialize;

use super::phrase::Owner;
use super::{Analysis, Error, Kind, Language, Marker, Meaning, spelling};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TextReference {
    pub sentence: usize,
    pub mention: Option<usize>,
    pub name: Option<String>,
}

/// Resolves explicit references across expressions in the order they are analyzed.
pub struct Discourse<'a> {
    language: &'a Language,
    mentions: Vec<Vec<String>>,
}

impl<'a> Discourse<'a> {
    pub(super) fn new(language: &'a Language) -> Self {
        Self {
            language,
            mentions: Vec::new(),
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
        let mut mentions = Vec::new();
        self.visit(meaning, &mut references, &mut mentions)?;
        self.mentions.push(mentions);
        Ok(references)
    }

    fn visit(
        &self,
        node: &Meaning,
        references: &mut HashMap<Owner, TextReference>,
        mentions: &mut Vec<String>,
    ) -> Result<(), Error> {
        match node {
            Meaning::Name { name } => mentions.push(spelling::format_name(name, " ")),
            Meaning::Word { root, arguments } => {
                let word = self.language.word(root);
                if word.marker == Some(Marker::DiscourseEntity) {
                    let [
                        Meaning::Number { exact: sentence },
                        Meaning::Number { exact: mention },
                    ] = arguments.as_slice()
                    else {
                        unreachable!("entity references have two literal indices");
                    };
                    let sentence = self.sentence_index(sentence)?;
                    let (mention, name) = mention
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| index.checked_sub(1))
                        .and_then(|offset| {
                            self.mentions[sentence - 1]
                                .get(offset)
                                .map(|name| (offset + 1, name))
                        })
                        .ok_or_else(|| {
                            Error::new(format!(
                                "Sentence {sentence} has no name mention {mention}."
                            ))
                        })?;
                    references.insert(
                        node.into(),
                        TextReference {
                            sentence,
                            mention: Some(mention),
                            name: Some(name.clone()),
                        },
                    );
                    mentions.push(name.clone());
                } else {
                    for (argument, &kind) in arguments.iter().zip(&word.takes) {
                        if kind == Kind::StatementIndex
                            && let Meaning::Number { exact } = argument
                        {
                            references.insert(
                                argument.into(),
                                TextReference {
                                    sentence: self.sentence_index(exact)?,
                                    mention: None,
                                    name: None,
                                },
                            );
                        }
                        self.visit(argument, references, mentions)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn sentence_index(&self, exact: &str) -> Result<usize, Error> {
        exact.parse::<usize>()
            .ok()
            .filter(|&index| (1..=self.mentions.len()).contains(&index))
            .ok_or_else(|| Error::new(format!(
                "Sentence {} can only refer to an earlier sentence. Sentence {exact} is unavailable.",
                self.mentions.len() + 1
            )))
    }
}
