use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::phrase::{Owner, Phrase};
use super::{Analysis, Error, Form, Kind, Language, Marker, Meaning, TextRange, spelling};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RelativeTarget {
    Topic,
    Other,
    PolarQuestion,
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

#[derive(Clone, PartialEq, Eq)]
enum NamedEntity {
    Name(String),
    Label(String),
}

#[derive(Clone)]
pub(super) struct ResolvedReference {
    pub target: TextReference,
    entity: Option<NamedEntity>,
}

impl ResolvedReference {
    pub(super) fn proper_name(&self) -> Option<&str> {
        match self.entity.as_ref()? {
            NamedEntity::Name(name) => Some(name),
            NamedEntity::Label(_) => None,
        }
    }

    pub(super) fn entity_term(&self) -> Option<Meaning> {
        Some(match self.entity.as_ref()? {
            NamedEntity::Name(name) => Meaning::Name { name: name.clone() },
            NamedEntity::Label(name) => Meaning::DiscourseReference { name: name.clone() },
        })
    }
}

#[derive(Clone, Default)]
struct Participants {
    topic: Option<ResolvedReference>,
    other: Option<ResolvedReference>,
}

struct SentenceContext {
    participants: Participants,
    statement: Option<TextReference>,
    polar_question: Option<TextReference>,
}

/// How much of the formal wording to keep in an English rendering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnglishStyle {
    #[default]
    Exact,
    Natural,
}

/// Resolves explicit references across expressions in the order they are analyzed.
pub struct Discourse<'a> {
    language: &'a Language,
    pub(super) style: EnglishStyle,
    pub(super) pronouns: HashMap<String, (usize, &'a str)>,
    previous: Option<SentenceContext>,
    labels: HashMap<String, (TextReference, Option<String>)>,
    withdrawn: HashSet<usize>,
    sentence: usize,
}

impl<'a> Discourse<'a> {
    pub(super) fn new(language: &'a Language) -> Self {
        Self {
            language,
            style: EnglishStyle::Exact,
            pronouns: HashMap::new(),
            previous: None,
            labels: HashMap::new(),
            withdrawn: HashSet::new(),
            sentence: 0,
        }
    }

    pub fn with_english_style(mut self, style: EnglishStyle) -> Self {
        self.style = style;
        self
    }

    pub fn analyze(&mut self, source: &str) -> Result<Analysis, Error> {
        let tokens = spelling::tokenize(self.language, source, false)?;
        Ok(self
            .language
            .project(&tokens, false, false, Some(self))?
            .analysis)
    }

    /// Translate a line of prose, retaining references between sentences and lines.
    pub fn translate_line(&mut self, source: &str) -> Result<String, Error> {
        let tokens = spelling::tokenize(self.language, source, false)?;
        let mut output = String::new();
        for sentence in
            tokens.split_inclusive(|token| matches!(token.token, spelling::Token::End(_)))
        {
            let analysis = self
                .language
                .project(sentence, false, false, Some(self))?
                .analysis;
            if !output.is_empty() {
                output.push(' ');
            }
            // Standalone nouns and quantities normally have no terminal punctuation.
            if matches!(
                sentence.last().map(|t| &t.token),
                Some(spelling::Token::End('.'))
            ) && !analysis.english.ends_with(['.', '?', '!'])
            {
                output.push_str(&spelling::capitalize(&analysis.english));
                output.push('.');
            } else {
                output.push_str(&analysis.english);
            }
        }
        Ok(output)
    }

    pub(super) fn resolve(
        &mut self,
        parsed: &super::parser::Parsed,
        written: &Phrase,
    ) -> Result<HashMap<Owner, ResolvedReference>, Error> {
        let meaning = &parsed.meaning;
        let mut references = HashMap::new();
        let head = self.language.utterance_head(meaning);
        let withdrawn = match head {
            Meaning::Word { root, .. }
                if matches!(
                    self.language.word(root).grammar.relative_to,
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
        self.check_marked_value(head, &references)?;
        self.language
            .check_conflicting_claims(parsed, &references)?;
        if let Some(assertion @ Meaning::Word { arguments, .. }) =
            self.language.asserted_content(meaning)
            && self.language.has_marker(assertion, Marker::Existential)
            && let Some(
                binding @ Meaning::Binding {
                    name, restriction, ..
                },
            ) = arguments.last()
            && restriction
                .as_ref()
                .is_none_or(|class| self.language.word(class).grammar.takes[0] == Kind::Entity)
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
                (
                    TextReference {
                        name: Some(spelling::format_name(name, " ")),
                        sentence: self.sentence,
                        target,
                    },
                    restriction.clone(),
                ),
            );
        }
        let participants = if matches!(head, Meaning::Word { root, arguments }
            if arguments.is_empty()
            && self.language.word(root).grammar.result == Kind::Utterance
            && matches!(self.language.word(root).grammar.relative_to, None | Some(RelativeTarget::PolarQuestion)))
        {
            self.previous
                .as_ref()
                .map(|context| context.participants.clone())
                .unwrap_or_default()
        } else {
            self.participants(head, &references, written)
        };
        let polar_question = matches!(head, Meaning::Word { root, arguments }
            if self.language.word(root).grammar.marker == Some(Marker::Question)
                && arguments[0].question_values(root).next().is_none());
        let sentence = || TextReference {
            name: None,
            sentence: self.sentence,
            target: TextRange {
                start: 0,
                end: written.text.encode_utf16().count(),
            },
        };
        self.previous = Some(SentenceContext {
            participants,
            statement: self.language.is_statement(meaning).then(sentence),
            polar_question: polar_question.then(sentence),
        });
        if self.style == EnglishStyle::Natural {
            if let Some(index) = withdrawn {
                self.pronouns.retain(|_, (sentence, _)| *sentence != index);
            }
            if let Some(claim) = self.language.asserted_content(meaning) {
                self.remember_pronouns(claim);
            }
        }
        self.withdrawn.extend(withdrawn);
        self.sentence += 1;
        Ok(references)
    }

    // Only positive, asserted class predicates license a personal pronoun.
    // A name alone, a question or a claim nested in a belief cannot do so.
    fn remember_pronouns(&mut self, claim: &Meaning) {
        let Meaning::Word { root, arguments } = claim else {
            return;
        };
        let word = self.language.word(root);
        if word.grammar.marker == Some(Marker::Conjunction) {
            for clause in arguments {
                self.remember_pronouns(clause);
            }
        } else if let Some(possessive) = word.english.general.subject_possessive.as_deref()
            && let Some(Meaning::Name { name }) = arguments.first()
        {
            self.pronouns
                .insert(name.clone(), (self.sentence, possessive));
        }
    }

    fn visit(
        &self,
        node: &Meaning,
        withdrawn: Option<usize>,
        references: &mut HashMap<Owner, ResolvedReference>,
    ) -> Result<(), Error> {
        if let Meaning::Binding { body, .. } = node {
            return self.visit(body, withdrawn, references);
        }
        if let Meaning::ClassEntity { arguments, .. } = node {
            for argument in arguments {
                self.visit(argument, withdrawn, references)?;
            }
            return Ok(());
        }
        if let Meaning::DiscourseReference { name } = node {
            let (reference, _) = self.labels.get(name).ok_or_else(|| {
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
            references.insert(
                node.into(),
                ResolvedReference {
                    target: reference.clone(),
                    entity: Some(NamedEntity::Label(name.clone())),
                },
            );
            return Ok(());
        }
        let Meaning::Word { root, arguments } = node else {
            return Ok(());
        };
        if let Some(target) = self.language.word(root).grammar.relative_to {
            let reference = self.resolve_relative(root, target)?;
            references.insert(node.into(), reference);
        }
        for (argument, expected) in arguments
            .iter()
            .zip(&self.language.word(root).grammar.takes)
        {
            self.visit(argument, withdrawn, references)?;
            if expected.entity_role().is_some()
                && let Some(NamedEntity::Label(name)) = entity_identity(argument, references)
                && let Some((_, Some(class))) = self.labels.get(&name)
            {
                self.language.check_entity_role(*expected, class)?;
            }
        }
        Ok(())
    }

    fn resolve_relative(
        &self,
        root: &str,
        target: RelativeTarget,
    ) -> Result<ResolvedReference, Error> {
        let previous = self.previous.as_ref().ok_or_else(|| {
            Error::new(format!("`{root}` needs a preceding sentence.")).with_guidance(
                "Reference needs context",
                format!("Add a sentence that establishes what {root} refers to."),
                [],
            )
        })?;
        let participants = &previous.participants;
        Ok(match target {
            RelativeTarget::PolarQuestion => {
                let target = previous.polar_question.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a yes-or-no question in the preceding sentence."))
                })?;
                ResolvedReference { target, entity: None }
            }
            RelativeTarget::Statement | RelativeTarget::Retraction | RelativeTarget::Replacement => {
                let target = previous.statement.clone().ok_or_else(|| {
                    Error::new(format!("`{root}` needs a statement in the preceding sentence."))
                })?;
                ResolvedReference { target, entity: None }
            }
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
                        format!("Use {root} only when the preceding clause has exactly one entity after the subject and that entity has a name or label. An unnamed object also counts. Otherwise, repeat the name or use a label."),
                        [],
                    )
            })?,
        })
    }

    fn check_marked_value(
        &self,
        node: &Meaning,
        references: &HashMap<Owner, ResolvedReference>,
    ) -> Result<(), Error> {
        if let Meaning::Word { root, arguments } = node
            && matches!(
                self.language.word(root).grammar.marker,
                Some(Marker::Topic | Marker::Focus)
            )
            && (self.language.has_unresolved_value(&arguments[0])
                || !self.contains_value(&arguments[1], &arguments[0], references))
        {
            return Err(Error::new(format!("`{root}` needs a value that also appears in its clause."))
                .with_guidance("Value missing from clause",
                    "Choose an argument or expression already present in the clause, or add it in its intended role.",
                    []));
        }
        Ok(())
    }

    fn contains_value(
        &self,
        node: &Meaning,
        value: &Meaning,
        references: &HashMap<Owner, ResolvedReference>,
    ) -> bool {
        if self.same_value(node, value, references) {
            return true;
        }
        match node {
            Meaning::Word { arguments, .. } | Meaning::ClassEntity { arguments, .. } => arguments
                .iter()
                .any(|child| self.contains_value(child, value, references)),
            Meaning::Binding { body, .. } => self.contains_value(body, value, references),
            _ => false,
        }
    }

    fn same_value(
        &self,
        left: &Meaning,
        right: &Meaning,
        references: &HashMap<Owner, ResolvedReference>,
    ) -> bool {
        if let Some(identity) = entity_identity(left, references) {
            return entity_identity(right, references).as_ref() == Some(&identity);
        }
        match (left, right) {
            (
                Meaning::Word {
                    root: left_root,
                    arguments: left,
                },
                Meaning::Word {
                    root: right_root,
                    arguments: right,
                },
            ) => {
                left_root == right_root
                    && left.len() == right.len()
                    && (left
                        .iter()
                        .zip(right)
                        .all(|(left, right)| self.same_value(left, right, references))
                        || self.language.word(left_root).grammar.marker == Some(Marker::Set)
                            && self.same_value(&left[0], &right[1], references)
                            && self.same_value(&left[1], &right[0], references))
            }
            _ => left == right,
        }
    }

    fn participants(
        &self,
        node: &Meaning,
        references: &HashMap<Owner, ResolvedReference>,
        written: &Phrase,
    ) -> Participants {
        let Meaning::Word { root, arguments } = node else {
            return Participants::default();
        };
        let word = self.language.word(root);
        if word.grammar.marker == Some(Marker::Topic) {
            return Participants {
                topic: named_entity(&arguments[0], references, written, self.sentence),
                other: None,
            };
        }
        if word.grammar.marker == Some(Marker::Focus) {
            return self.participants(&arguments[1], references, written);
        }
        if word.grammar.marker == Some(Marker::Conjunction) {
            return Participants {
                topic: self
                    .shared_subject(node, references)
                    .and_then(|subject| named_entity(subject, references, written, self.sentence)),
                other: None,
            };
        }
        if matches!(
            word.grammar.marker,
            Some(
                Marker::Negation
                    | Marker::Truth
                    | Marker::Falsity
                    | Marker::TimeAnchor
                    | Marker::Past
                    | Marker::Future
            )
        ) || word.grammar.form == Form::Utterance
            && Kind::Proposition.accepts(word.grammar.takes[0])
        {
            return self.participants(&arguments[0], references, written);
        }
        if word.grammar.form != Form::Frame || !Kind::Proposition.accepts(word.grammar.result) {
            return Participants::default();
        }

        let topic = named_entity(&arguments[0], references, written, self.sentence);
        let mut counterparts = arguments[1..]
            .iter()
            .zip(&word.grammar.takes[1..])
            .filter_map(|(argument, kind)| kind.is_entity().then_some(argument));
        let other = counterparts
            .next()
            .filter(|_| counterparts.next().is_none())
            .and_then(|argument| named_entity(argument, references, written, self.sentence));

        Participants { topic, other }
    }

    fn shared_subject<'m>(
        &self,
        node: &'m Meaning,
        references: &HashMap<Owner, ResolvedReference>,
    ) -> Option<&'m Meaning> {
        let Meaning::Word { root, arguments } = node else {
            return None;
        };
        let word = self.language.word(root);
        match word.grammar.marker {
            Some(Marker::Conjunction) => {
                let first = self.shared_subject(&arguments[0], references)?;
                let second = self.shared_subject(&arguments[1], references)?;
                self.same_value(first, second, references).then_some(first)
            }
            Some(
                Marker::Negation
                | Marker::Truth
                | Marker::Falsity
                | Marker::TimeAnchor
                | Marker::Past
                | Marker::Future,
            ) => self.shared_subject(&arguments[0], references),
            _ if word.grammar.form == Form::Frame
                && Kind::Proposition.accepts(word.grammar.result) =>
            {
                entity_identity(&arguments[0], references)?;
                Some(&arguments[0])
            }
            _ => None,
        }
    }
}

fn entity_identity(
    node: &Meaning,
    references: &HashMap<Owner, ResolvedReference>,
) -> Option<NamedEntity> {
    match node {
        Meaning::Name { name } => Some(NamedEntity::Name(name.clone())),
        _ => references.get(&node.into())?.entity.clone(),
    }
}

fn named_entity(
    node: &Meaning,
    references: &HashMap<Owner, ResolvedReference>,
    written: &Phrase,
    sentence: usize,
) -> Option<ResolvedReference> {
    let owner = node.into();
    let entity = entity_identity(node, references)?;
    let (NamedEntity::Name(name) | NamedEntity::Label(name)) = &entity;
    // The final mark on a named entity is the name itself, after its introducer.
    let (range, _) = written.marks.iter().rfind(|(_, mark)| *mark == owner)?;
    let target = TextRange::from_bytes(&written.text, range.clone())
        .expect("renderer produces character boundaries");
    Some(ResolvedReference {
        target: TextReference {
            name: Some(spelling::format_name(name, " ")),
            sentence,
            target,
        },
        entity: Some(entity),
    })
}
