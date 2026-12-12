use std::{collections::HashMap, ops::Range};

use super::spelling::{LocatedToken, Token};
use super::{Error, FRAME_POWER, Form, Kind, Language, Marker, Meaning, TimePosition, Word};

const MAX_NESTING: usize = 96;
const MAX_TOKENS: usize = 1024;

pub(super) struct Parsed {
    pub meaning: Meaning,
    // The operand Vec keeps its allocation when a conjunction moves into its parent.
    pub conjunctions: HashMap<*const Meaning, [Range<usize>; 2]>,
}

pub(super) fn parse(
    language: &Language,
    tokens: &[LocatedToken],
    spoken: bool,
) -> Result<Parsed, Error> {
    let mut parser = Parser {
        language,
        tokens,
        pos: 0,
        depth: 0,
        binders: Vec::new(),
        question: false,
        pending_argument: false,
        spoken,
        numbers: Vec::new(),
        conjunctions: HashMap::new(),
    };
    if tokens.is_empty() {
        return Err(Error::new("Enter a Systean expression.".into()));
    }
    let has_terminator = tokens
        .last()
        .is_some_and(|entry| matches!(entry.token, Token::End(_)));
    if tokens.len() - usize::from(has_terminator) > MAX_TOKENS {
        return Err(Error::new(format!(
            "A sentence may contain at most {MAX_TOKENS} grammar tokens."
        )));
    }
    let (mut meaning, kind) = parser.expression(Kind::Any, 0, true)?;
    if kind == Kind::Any {
        return Err(parser.error("A standalone expression needs a definite type."));
    }
    if let Some(Token::End(mark)) = parser.tokens.get(parser.pos).map(|entry| &entry.token) {
        let head = language.utterance_head(&meaning);
        if *mark == '?' && !language.has_marker(head, Marker::Question) {
            let question = language.marker(Marker::Question);
            return Err(parser.error(format!("A question must start with `{question}`.")).with_guidance(
                "Missing question marker",
                format!("Start the sentence with {question} to ask a question, or use a period for a statement."),
                [],
            ));
        }
        if *mark == '!'
            && ![Marker::Command, Marker::Request, Marker::Expression]
                .into_iter()
                .any(|marker| language.has_marker(head, marker))
        {
            return Err(
                parser.error("Only a command, request, or expressed emotion can end in `!`.")
            );
        }
        parser.pos += 1;
    }
    if parser.pos != tokens.len() {
        return Err(parser.error("Unexpected word after a complete expression.").with_guidance(
            "Extra text after a complete expression",
            if spoken {
                format!("If a new sentence starts here, put {} before it.", language.syntax.utterance_end)
            } else {
                "If a new sentence starts here, put sentence punctuation before it. If this belongs to the same sentence, check which words the predicate takes.".into()
            },
            [],
        ));
    }
    check_arguments(
        language,
        &mut meaning,
        Kind::Any,
        true,
        &mut parser.numbers.into_iter(),
        &mut Vec::new(),
    )?;
    check_time_scope(language, &meaning, ALL_TIMES, false)
        .map_err(|error| error.at(tokens[0].span.start..tokens[tokens.len() - 1].span.end))?;
    Ok(Parsed {
        meaning,
        conjunctions: parser.conjunctions,
    })
}

const EARLIER: u8 = 1;
const NOW: u8 = 2;
const LATER: u8 = 4;
const ALL_TIMES: u8 = EARLIER | NOW | LATER;

fn accepts_left(rule: &Word, kind: Kind) -> bool {
    if rule.grammar.marker == Some(Marker::Reason) {
        kind == Kind::Utterance || kind.is_proposition()
    } else {
        rule.grammar.takes[0].accepts(kind)
    }
}

fn time_directions(language: &Language, time: &Meaning) -> u8 {
    match language.time_position(time) {
        TimePosition::Past => EARLIER,
        TimePosition::Future => LATER,
        TimePosition::Open if language.has_marker(time, Marker::Now) => NOW,
        TimePosition::Open => ALL_TIMES,
    }
}

fn viable_time_directions(directions: u8) -> Result<u8, Error> {
    if directions == 0 {
        return Err(
            Error::new("This clause has conflicting time constraints.".into()).with_guidance(
                "Conflicting times",
                "Choose a tense compatible with the stated time, or give the time on its own.",
                [],
            ),
        );
    }
    Ok(directions)
}

fn check_time_scope(
    language: &Language,
    node: &Meaning,
    allowed: u8,
    anchored: bool,
) -> Result<u8, Error> {
    let allowed = viable_time_directions(allowed)?;
    let (root, arguments) = match node {
        Meaning::Word { root, arguments }
        | Meaning::ClassEntity {
            root, arguments, ..
        } => (root, arguments),
        Meaning::Binding { body, .. } => {
            check_time_scope(language, body, ALL_TIMES, false)?;
            return Ok(allowed);
        }
        _ => return Ok(allowed),
    };
    match language.word(root).grammar.marker {
        Some(Marker::TimeAnchor) => {
            if anchored {
                return Err(Error::new("Give this clause a single time anchor.".into())
                    .with_guidance(
                        "Repeated time anchor",
                        "Combine the date and clock time in one anchor, or use one time window.",
                        [],
                    ));
            }
            let time = time_directions(language, &arguments[1]);
            let possible = check_time_scope(language, &arguments[0], allowed & time, true)?;
            check_time_scope(language, &arguments[1], ALL_TIMES, false)?;
            Ok(possible)
        }
        Some(Marker::Past) => {
            check_time_scope(language, &arguments[0], allowed & EARLIER, anchored)
        }
        Some(Marker::Future) => {
            check_time_scope(language, &arguments[0], allowed & LATER, anchored)
        }
        Some(Marker::Truth) => check_time_scope(language, &arguments[0], allowed, anchored),
        Some(Marker::Conjunction) => {
            let mut possible = allowed;
            for argument in arguments {
                possible &= check_time_scope(language, argument, allowed, anchored)?;
            }
            if anchored || allowed != ALL_TIMES {
                viable_time_directions(possible)
            } else {
                Ok(allowed)
            }
        }
        Some(Marker::EventAfter) => {
            let first = check_time_scope(language, &arguments[0], allowed, anchored)?;
            let earlier = if first & LATER == 0 {
                EARLIER
            } else {
                ALL_TIMES
            };
            check_time_scope(language, &arguments[1], earlier, false)?;
            Ok(first)
        }
        _ => {
            for argument in arguments {
                check_time_scope(language, argument, ALL_TIMES, false)?;
            }
            Ok(allowed)
        }
    }
}

fn check_arguments(
    language: &Language,
    meaning: &mut Meaning,
    expected: Kind,
    allows_class_entity: bool,
    numbers: &mut impl Iterator<Item = Range<usize>>,
    scopes: &mut Vec<(Option<String>, Option<String>)>,
) -> Result<(), Error> {
    match meaning {
        Meaning::Word { root, arguments } => {
            let word = language.word(root);
            if word.grammar.marker == Some(Marker::AnyIntensity) && expected != Kind::Intensity {
                return Err(Error::new(format!("`{root}` needs an intensity slot.")));
            }
            if word.grammar.result == Kind::Any && expected == Kind::Any {
                return Err(Error::new(format!(
                    "`{root}` needs a position that determines its type."
                )));
            }
            if word.grammar.form == Form::Quantifier {
                let body = arguments.last().expect("quantified body");
                let scope = match body {
                    Meaning::Binding {
                        name, restriction, ..
                    } => (Some(name.clone()), restriction.clone()),
                    _ => (
                        None,
                        language
                            .restricted_body(word.grammar.marker, body)
                            .filter(|(root, _, _)| language.word(root).is_entity_class())
                            .map(|(root, _, _)| root.to_owned()),
                    ),
                };
                scopes.push(scope);
            }
            let mut dimension = word.grammar.dimension;
            let kinds = word.argument_kinds(arguments.len());
            for (argument, &kind) in arguments.iter_mut().zip(kinds) {
                if kind == Kind::Measure
                    && let Meaning::Word { root: unit, .. } = argument
                    && let Some(actual) = language.word(unit).grammar.dimension
                {
                    if let Some(expected) = dimension
                        && actual != expected
                    {
                        return Err(Error::new(format!(
                            "Wrong unit for `{root}`. Expected a measurement of {expected}, but `{unit}` gives a measurement of {actual}."
                        )));
                    }
                    if word.grammar.same_dimension {
                        dimension = Some(actual);
                    }
                }
                let direct_entity = kind.is_entity()
                    && word.grammar.form == Form::Frame
                    && word.grammar.result.is_proposition();
                check_arguments(language, argument, kind, direct_entity, numbers, scopes)?;
            }
            if word.grammar.form == Form::Quantifier {
                scopes.pop();
            }
        }
        Meaning::Binding { body, .. } => {
            check_arguments(language, body, expected, false, numbers, scopes)?;
        }
        Meaning::BoundEntity | Meaning::BoundReference { .. }
            if expected.entity_role().is_some() =>
        {
            let scope = match meaning {
                Meaning::BoundReference { name, .. } => scopes
                    .iter()
                    .rev()
                    .find(|(label, _)| label.as_ref() == Some(name)),
                _ => scopes.last(),
            };
            if let Some((_, Some(class))) = scope {
                language.check_entity_role(expected, class)?;
            }
        }
        Meaning::ClassEntity {
            root, arguments, ..
        } => {
            if !allows_class_entity {
                return Err(Error::new(format!(
                    "Use `{root}` directly as the subject or an argument of a predicate. Use a quantified label if you need to refer to the same entity in more than one place."
                )));
            }
            for argument in arguments {
                check_arguments(language, argument, Kind::Entity, true, numbers, scopes)?;
            }
        }
        Meaning::Number { exact } => {
            let span = numbers.next().expect("a number has a source span");
            let valid = match expected {
                Kind::Count => !exact.starts_with('-') && !exact.contains('.'),
                Kind::Intensity | Kind::Probability => {
                    exact == "1" || exact == "0" || exact.starts_with("0.")
                }
                _ => true,
            };
            if !valid {
                return Err(Error::new(format!(
                    "`{exact}` is outside the domain of {expected:?}."
                ))
                .at(span));
            }
        }
        Meaning::QuestionValue { kind } => {
            if matches!(expected, Kind::Any | Kind::Proposition) {
                return Err(Error::new(
                    "A queried value needs an explicitly typed position.".into(),
                ));
            }
            *kind = expected;
        }
        _ => {}
    }
    Ok(())
}

struct Parser<'a> {
    language: &'a Language,
    tokens: &'a [LocatedToken],
    pos: usize,
    depth: usize,
    binders: Vec<(Option<String>, Kind)>,
    question: bool,
    pending_argument: bool,
    spoken: bool,
    numbers: Vec<Range<usize>>,
    conjunctions: HashMap<*const Meaning, [Range<usize>; 2]>,
}

impl Parser<'_> {
    fn error(&self, message: impl Into<String>) -> Error {
        let message = message.into();
        self.error_at(self.pos, message)
    }

    fn error_at(&self, index: usize, message: impl Into<String>) -> Error {
        let message = message.into();
        let token = self.tokens.get(index).and_then(LocatedToken::word);
        let span = self
            .tokens
            .get(index)
            .map(|token| token.span.clone())
            .unwrap_or_else(|| {
                let end = self.tokens.last().map_or(0, |token| token.span.end);
                end..end
            });
        let mut error = Error::new(message).at(span);
        error.word = Some((index + 1, token.map(str::to_owned)));
        error
    }

    fn expected_error(
        &self,
        error: Error,
        expected: Kind,
        actual: Option<Kind>,
        start: usize,
    ) -> Error {
        let title = if actual.is_none() {
            "Missing argument"
        } else {
            "Wrong kind of argument"
        };
        let (help, example) = match expected {
            Kind::Proposition => {
                let connector = start
                    .checked_sub(1)
                    .and_then(|index| self.tokens[index].word())
                    .and_then(|word| self.language.lookup(word))
                    .filter(|(_, rule)| {
                        rule.grammar.form == Form::Infix
                            && rule.grammar.takes == [Kind::Proposition; 2]
                    });
                let instruction = if actual == Some(Kind::Entity) {
                    "You have a subject here. Add a predicate to make it a complete clause."
                } else {
                    "Put a complete clause here, with a predicate and its arguments."
                };
                let help = connector.map_or_else(
                    || instruction.to_owned(),
                    |(root, _)| format!("{} joins two clauses. {instruction}", root),
                );
                let predicate = |word: &Word| {
                    word.grammar.form == Form::Frame
                        && word.grammar.takes == [Kind::Entity]
                        && Kind::Proposition.accepts(word.grammar.result)
                };
                let example = self
                    .language
                    .words
                    .get_key_value("viv")
                    .filter(|(_, word)| predicate(word))
                    .or_else(|| self.language.words.iter().find(|(_, word)| predicate(word)))
                    .map(|(root, _)| format!("{} {}", self.language.marker(Marker::Speaker), root));
                return error.with_guidance("Complete the clause", help, example);
            }
            Kind::Entity => (
                "Use a common noun, a name, or a pronoun for the person, thing, or group in this slot.",
                Some(self.language.marker(Marker::Addressee).to_owned()),
            ),
            Kind::Text => (
                "Put the text you want to quote in quotation marks.",
                Some("“hello”".into()),
            ),
            Kind::Count => ("Use a whole number of zero or more.", Some("12".into())),
            Kind::Number => ("Use an exact number here.", Some("2.5".into())),
            Kind::Probability | Kind::Intensity => (
                "Use a word for the degree, or a number between 0 and 1.",
                Some("0.5".into()),
            ),
            Kind::Temporal => (
                "Use a date or time for this slot.",
                Some("2028-02-29".into()),
            ),
            Kind::Instant => (
                "Use the utterance instant or give a date, clock time, and explicit UTC offset.",
                Some("29 fevral 2028 at 8:30 utu".into()),
            ),
            Kind::Interval => (
                "Give the start and end dates of the interval.",
                Some("2028-02-29/2028-03-01".into()),
            ),
            Kind::Any => return error,
            _ => return error,
        };
        error.with_guidance(title, help, example)
    }

    fn word(&self) -> Option<&str> {
        self.tokens.get(self.pos).and_then(LocatedToken::word)
    }

    fn expression(
        &mut self,
        expected: Kind,
        min: u8,
        outer: bool,
    ) -> Result<(Meaning, Kind), Error> {
        self.expression_with_subject(expected, min, outer, None)
    }

    fn expression_with_subject(
        &mut self,
        expected: Kind,
        min: u8,
        outer: bool,
        subject: Option<&Meaning>,
    ) -> Result<(Meaning, Kind), Error> {
        if self.depth == MAX_NESTING {
            return Err(self.error("This expression is nested too deeply."));
        }
        self.depth += 1;
        let result = self.expression_inner(expected, min, outer, subject);
        self.depth -= 1;
        result
    }

    // A month section requires a month. A time of day may also stand alone.
    fn time_description(&mut self) -> Result<Option<Meaning>, Error> {
        let mut parts = Vec::new();
        let component = |token: Option<&str>, kind| {
            let (root, word) = self.language.lookup(token?)?;
            (word.grammar.time_part == Some(kind)).then(|| Meaning::TimePart { root: root.into() })
        };
        if let Some(section) = component(self.word(), super::TimePart::MonthSection) {
            parts.push(section);
            self.pos += 1;
        }
        if let Some((root, _)) = self.word().and_then(|text| self.language.lookup(text))
            && self
                .language
                .syntax
                .named_calendar
                .as_ref()
                .is_some_and(|cal| cal.months.iter().any(|name| name == root))
        {
            parts.push(Meaning::TimePart { root: root.into() });
            self.pos += 1;
        } else if !parts.is_empty() {
            return Err(self.error("Follow the month section with a month name."));
        }
        if let Some(period) = component(self.word(), super::TimePart::DayPeriod) {
            parts.push(period);
            self.pos += 1;
        }
        Ok((!parts.is_empty()).then_some(Meaning::TimeDescription { parts }))
    }

    fn expression_inner(
        &mut self,
        expected: Kind,
        min: u8,
        outer: bool,
        subject: Option<&Meaning>,
    ) -> Result<(Meaning, Kind), Error> {
        let start = self.pos;
        let mut shares_subject = self.word() != Some(&self.language.syntax.group[0]);
        let seed = subject.filter(|_| self.starts_shared_predicate());
        let (mut value, mut kind) = match seed {
            Some(subject) => (subject.clone(), Kind::Entity),
            None => self.atom(expected, outer)?,
        };
        // A price frame already has separate Number and Currency slots.
        if kind == Kind::Number
            && (expected.is_entity() || matches!(expected, Kind::Any | Kind::Proposition))
            && let Some((root, unit)) = self.word().and_then(|token| self.language.lookup(token))
            && unit.is_currency_unit()
        {
            self.pos += 1;
            value = Meaning::word(root, vec![value]);
            kind = Kind::Entity;
        }
        let mut frame_used = false;
        // After a conjunction a noun with its own predicate introduces a new subject.
        // At a clause boundary the noun itself predicates a class of the shared subject.
        if shares_subject
            && let Some(subject) = subject
            && let Meaning::ClassEntity {
                root,
                arguments,
                modifiers,
            } = &mut value
            && modifiers.is_empty()
            && self.language.word(root).grammar.takes.len() == arguments.len() + 1
            && self.at_frame_boundary(Kind::Proposition)
        {
            arguments.insert(0, subject.clone());
            value = Meaning::word(std::mem::take(root), std::mem::take(arguments));
            kind = Kind::Proposition;
            frame_used = true;
        }
        while let Some((root, rule)) = self.word().and_then(|token| self.language.lookup(token)) {
            if rule.grammar.form == Form::Frame
                && !frame_used
                && min <= FRAME_POWER
                && rule.grammar.takes[0].accepts(kind)
            {
                if self.spoken && rule.grammar.symbol.as_deref() == self.word() {
                    return Err(self.error(format!(
                        "Pronounce the full word for `{}`.",
                        self.word().expect("measurement symbol")
                    )));
                }
                self.pos += 1;
                value = self.frame(root, rule, value)?;
                kind = rule.grammar.result;
                frame_used = true;
                shares_subject = true;
                continue;
            }
            if rule.grammar.marker == Some(Marker::Negation) && !frame_used && min <= FRAME_POWER {
                let negation = root;
                let next = self.tokens.get(self.pos + 1).and_then(LocatedToken::word);
                if let Some((root, rule)) = next.and_then(|word| self.language.lookup(word))
                    && rule.grammar.form == Form::Frame
                    && rule.grammar.takes[0].accepts(kind)
                    && Kind::Proposition.accepts(rule.grammar.result)
                {
                    self.pos += 2;
                    value = Meaning::word(negation, vec![self.frame(root, rule, value)?]);
                    kind = Kind::Proposition;
                    frame_used = true;
                    shares_subject = true;
                    continue;
                }
            }
            if !matches!(rule.grammar.form, Form::Infix | Form::UtteranceInfix)
                || rule.grammar.precedence < min
                || (rule.grammar.form == Form::UtteranceInfix && !outer)
            {
                break;
            }
            if !accepts_left(rule, kind) {
                break;
            }
            let connector = self.pos;
            self.pos += 1;
            let conjunction = rule.grammar.marker == Some(Marker::Conjunction);
            let carried = if conjunction && shares_subject {
                self.language.coordinated_subject(&value)
            } else {
                None
            };
            let right_in_group = self.word() == Some(&self.language.syntax.group[0]);
            let right = if rule.grammar.marker == Some(Marker::TimeAnchor)
                && let Some(description) = self.time_description()?
            {
                description
            } else {
                self.expression_with_subject(
                    rule.grammar.takes[1],
                    rule.grammar.precedence + 1,
                    false,
                    carried,
                )?
                .0
            };
            if rule.grammar.marker == Some(Marker::EventAfter)
                && !(self.is_occurrence(&value) && self.is_occurrence(&right))
            {
                return Err(self.error_at(connector, format!("`{root}` needs two affirmative clauses that each describe one occurrence."))
                    .with_guidance("Event order needs two occurrences",
                        "Give one occurrence on each side. Use a start or finish clause to name an explicit boundary.",
                        []));
            }
            let arguments = vec![value, right];
            if conjunction {
                self.conjunctions.insert(
                    arguments.as_ptr(),
                    [
                        self.tokens[start].span.start..self.tokens[connector - 1].span.end,
                        self.tokens[connector + 1].span.start..self.tokens[self.pos - 1].span.end,
                    ],
                );
            }
            value = Meaning::word(root, arguments);
            kind = rule.grammar.result;
            frame_used = true;
            shares_subject = conjunction && !right_in_group
                || rule.grammar.marker == Some(Marker::TimeAnchor) && shares_subject;
        }
        if !expected.accepts(kind) {
            let error = self.error_at(start, format!("Expected {expected:?}; found {kind:?}."));
            return Err(self.expected_error(error, expected, Some(kind), start));
        }
        self.check_role(expected, &value, start)?;
        Ok((value, kind))
    }

    fn check_role(&self, expected: Kind, value: &Meaning, start: usize) -> Result<(), Error> {
        if expected.entity_role().is_some()
            && let Meaning::ClassEntity {
                root, arguments, ..
            }
            | Meaning::Word { root, arguments } = value
        {
            if self.language.word(root).is_currency_unit() && !arguments.is_empty() {
                return match expected {
                    Kind::Money | Kind::Possession => Ok(()),
                    _ => Err(self.error_at(start, "A sum of money does not fit this role.")),
                };
            }
            self.language
                .check_entity_role(expected, root)
                .map_err(|error| self.error_at(start, error.message))?;
        }
        Ok(())
    }

    fn is_occurrence(&self, mut node: &Meaning) -> bool {
        while let Meaning::Word { root, arguments } = node {
            let word = self.language.word(root);
            if matches!(
                word.grammar.marker,
                Some(Marker::TimeAnchor | Marker::Past | Marker::Future)
            ) {
                node = &arguments[0];
            } else {
                return word.grammar.occurrence || word.grammar.result == Kind::SubjectiveEvent;
            }
        }
        false
    }

    fn starts_owner(&self, expected: Kind) -> bool {
        if self.pending_argument {
            return false;
        }
        match self.tokens.get(self.pos).map(|token| &token.token) {
            Some(Token::Name(_)) => true,
            Some(Token::Word(token)) if token == &self.language.syntax.group[0] => true,
            Some(Token::Word(token)) => self.language.lookup(token).is_some_and(|(_, word)| {
                // In a subject position a following relation is the predicate.
                if expected.is_entity() && word.is_relation() {
                    return true;
                }
                matches!(
                    word.grammar.marker,
                    Some(Marker::Speaker | Marker::Addressee | Marker::Reference)
                ) || word.english.general.plural_pronoun.is_some()
                    || matches!(
                        word.grammar.relative_to,
                        Some(
                            super::discourse::RelativeTarget::Topic
                                | super::discourse::RelativeTarget::Other
                        )
                    )
            }),
            _ => false,
        }
    }

    fn starts_shared_predicate(&self) -> bool {
        let word_at = |index| {
            self.tokens
                .get(index)
                .and_then(LocatedToken::word)
                .and_then(|token| self.language.lookup(token))
                .map(|(_, word)| word)
        };
        match word_at(self.pos) {
            Some(word) if word.grammar.marker == Some(Marker::Negation) => {
                word_at(self.pos + 1).is_some_and(Word::can_share_actor)
            }
            Some(word)
                if word.grammar.descriptive
                    && word_at(self.pos + 1)
                        .is_some_and(|next| next.grammar.descriptive || next.is_entity_class()) =>
            {
                false
            }
            Some(word) => word.can_share_actor(),
            None => false,
        }
    }

    fn frame(&mut self, root: &str, rule: &Word, first: Meaning) -> Result<Meaning, Error> {
        self.check_role(rule.grammar.takes[0], &first, self.pos - 1)?;
        let mut arguments = vec![first];
        for &kind in &rule.grammar.takes[1..] {
            if (rule.omits_last(arguments.len())
                || self
                    .language
                    .omitted_intensity(rule, arguments.len())
                    .is_some())
                && self.at_frame_boundary(rule.grammar.result)
            {
                break;
            }
            if rule.grammar.action_link {
                arguments.push(self.action_argument(root, rule, &arguments)?);
                continue;
            }
            let actor = if kind == Kind::Proposition && self.starts_shared_predicate() {
                self.language.infinitive_actor(rule, &arguments)
            } else {
                None
            };
            let pending = self.pending_argument;
            self.pending_argument |= rule
                .grammar
                .takes
                .get(arguments.len() + 1)
                .is_some_and(|k| *k != Kind::Intensity);
            let (argument, _) = self.expression_with_subject(
                kind,
                FRAME_POWER + u8::from(kind != Kind::Proposition),
                false,
                actor,
            )?;
            self.pending_argument = pending;
            arguments.push(argument);
        }
        Ok(Meaning::word(root, arguments))
    }

    fn action_argument(
        &mut self,
        root: &str,
        rule: &Word,
        arguments: &[Meaning],
    ) -> Result<Meaning, Error> {
        let start = self.pos;
        let actor = self.language.infinitive_actor(rule, arguments);
        let (argument, actual) = if self.starts_shared_predicate() {
            self.expression_with_subject(Kind::Proposition, FRAME_POWER, false, actor)?
        } else if self.word() == Some(&self.language.syntax.group[0]) {
            // A group can contain a noun or the expanded form of an action.
            self.expression(Kind::Any, FRAME_POWER + 1, false)?
        } else {
            return Ok(self.expression(Kind::Entity, FRAME_POWER + 1, false)?.0);
        };
        if Kind::Entity.accepts(actual) {
            return Ok(argument);
        }
        let frame = self.language.action_frame(&argument);
        if actor.is_none() || frame.and_then(|(_, args)| args.first()) != actor {
            return Err(self.error_at(
                start,
                format!("`{root}` needs a noun or an action by its own subject."),
            ));
        }
        // The implicit subject stands for the outer noun even in a chain of actions.
        if let Meaning::ClassEntity { .. } = &arguments[0] {
            let mut next = frame;
            while let Some((verb, args)) = next
                && matches!(args[0], Meaning::ActionSubject)
            {
                self.check_role(verb.grammar.takes[0], &arguments[0], start)?;
                next = args
                    .last()
                    .and_then(|tail| self.language.action_frame(tail));
            }
        }
        Ok(argument)
    }

    fn at_frame_boundary(&self, result: Kind) -> bool {
        match self.tokens.get(self.pos).map(|entry| &entry.token) {
            None | Some(Token::End(_)) => true,
            Some(Token::Word(word)) => {
                word == &self.language.syntax.group[1]
                    || self.language.lookup(word).is_some_and(|(_, next)| {
                        matches!(next.grammar.form, Form::Infix | Form::UtteranceInfix)
                            && accepts_left(next, result)
                    })
            }
            _ => false,
        }
    }

    fn atom(&mut self, expected: Kind, outer: bool) -> Result<(Meaning, Kind), Error> {
        let start = self.pos;
        let Some(token) = self.tokens.get(self.pos).map(|entry| &entry.token) else {
            let error = self.error(format!("Missing {expected:?}."));
            return Err(self.expected_error(error, expected, None, start));
        };
        if let Token::Name(name) = token {
            self.pos += 1;
            return Ok((Meaning::Name { name: name.clone() }, Kind::Entity));
        }
        let Token::Word(text) = token else {
            if let Token::Quote(text) = token {
                self.pos += 1;
                return Ok((Meaning::Text { text: text.clone() }, Kind::Text));
            }
            let error = self.error(format!("Missing {expected:?} before punctuation."));
            return Err(self.expected_error(error, expected, None, start));
        };
        self.pos += 1;
        let syntax = &self.language.syntax;
        match text.as_str() {
            word if word == syntax.group[0] => {
                let grouped_kind = if expected == Kind::Utterance || expected.is_entity() {
                    expected
                } else {
                    Kind::Any
                };
                let pending = std::mem::take(&mut self.pending_argument);
                let value = self.expression(grouped_kind, 0, false)?;
                self.pending_argument = pending;
                if self.word() != Some(&syntax.group[1]) {
                    let close = &syntax.group[1];
                    return Err(self
                        .error(format!("Close the group with `{close}`."))
                        .with_guidance(
                            "Unclosed group",
                            format!("Add {close} where the group ends so its scope is clear."),
                            [],
                        ));
                }
                self.pos += 1;
                return Ok(value);
            }
            word if self
                .language
                .lookup(word)
                .is_some_and(|(_, word)| word.grammar.marker == Some(Marker::Name)) =>
            {
                return Err(self
                    .error("Use a Systean name made of words with vowels after the name marker."));
            }
            word if word == syntax.question_value && self.question => {
                return Ok((Meaning::QuestionValue { kind: Kind::Any }, Kind::Any));
            }
            word if word == syntax.question_value => {
                return Err(
                    self.error("Use the question value marker in a typed slot inside a question.")
                );
            }
            word if self
                .language
                .lookup(word)
                .is_some_and(|(_, word)| word.grammar.marker == Some(Marker::Reference)) =>
            {
                if let Some(Token::Name(name)) = self.tokens.get(self.pos).map(|entry| &entry.token)
                {
                    self.pos += 1;
                    return Ok(
                        match self
                            .binders
                            .iter()
                            .find(|(label, _)| label.as_ref() == Some(name))
                        {
                            Some((_, kind)) => (
                                Meaning::BoundReference {
                                    name: name.clone(),
                                    kind: *kind,
                                },
                                *kind,
                            ),
                            None => (
                                Meaning::DiscourseReference { name: name.clone() },
                                Kind::Entity,
                            ),
                        },
                    );
                }
                if let Some((_, kind)) = self.binders.last() {
                    let value = if *kind == Kind::Entity {
                        Meaning::BoundEntity
                    } else {
                        Meaning::BoundValue { kind: *kind }
                    };
                    return Ok((value, *kind));
                }
                return Err(
                    self.error("A reference needs an explicit binder. Name the referent directly.")
                );
            }
            word if word == syntax.number[0] => {
                let exact = self.spoken_number()?;
                return Ok(self.number(exact, start));
            }
            word if word == syntax.calendar[0] => return self.spoken_calendar(),
            _ => {}
        }
        if let Some(calendar) = &self.language.syntax.named_calendar
            && self.calendar_start(text, self.word(), calendar)
        {
            return self.named_calendar(text, calendar);
        }
        if let Some(exact) = normalize_number(text) {
            return Ok(self.number(exact, start));
        }
        if syntax.digit(text).is_some()
            || syntax.magnitudes.contains_key(text)
            || [
                syntax.minus.as_str(),
                syntax.plus.as_str(),
                syntax.tens.as_str(),
                syntax.hundreds.as_str(),
            ]
            .contains(&text.as_str())
        {
            self.pos -= 1;
            let exact = self.conversational_number()?;
            return Ok(self.number(exact, start));
        }
        if let Some(value) = temporal(text) {
            let interval = value.contains('/');
            return Ok((Meaning::Temporal { value, interval }, temporal_kind(text)));
        }
        let Some((mut root, mut rule)) = self.language.lookup(text) else {
            return Err(self.error_at(self.pos - 1, "Unknown word.").with_guidance(
                "Unknown word",
                "Check the spelling, or look up the word you need in the dictionary.",
                [],
            ));
        };
        let mut modifiers = Vec::new();
        while rule.grammar.descriptive {
            if modifiers
                .iter()
                .any(|m: &Meaning| matches!(m, Meaning::Modifier { root: r } if r == root))
            {
                return Err(
                    self.error_at(self.pos - 1, "This property already describes the noun.")
                );
            }
            modifiers.push(Meaning::Modifier { root: root.into() });
            let Some(next) = self
                .word()
                .and_then(|token| self.language.lookup(token))
                .filter(|(_, word)| word.grammar.descriptive || word.is_entity_class())
            else {
                return Err(self.error_at(
                    self.pos - 1,
                    "A description in this position needs a noun after it.",
                ));
            };
            (root, rule) = next;
            self.pos += 1;
        }
        if rule.is_entity_class() {
            let mut arguments = Vec::new();
            for &kind in &rule.grammar.takes[1..] {
                arguments.push(self.expression(kind, FRAME_POWER + 1, false)?.0);
            }
            // Reserve later slots, even optional ones, for the enclosing verb.
            if arguments.is_empty() && self.starts_owner(expected) {
                arguments.push(self.expression(Kind::Entity, FRAME_POWER + 1, false)?.0);
            }
            return Ok((
                Meaning::ClassEntity {
                    root: root.into(),
                    modifiers,
                    arguments,
                },
                Kind::Entity,
            ));
        }
        let kind = if rule.grammar.result == Kind::Any {
            expected
        } else {
            rule.grammar.result
        };
        let arguments = match rule.grammar.form {
            Form::Value => Vec::new(),
            Form::Prefix | Form::Utterance
                if rule.grammar.form != Form::Utterance
                    || outer
                    || expected == Kind::Utterance
                        && rule.grammar.marker == Some(Marker::Question) =>
            {
                let previous_question = self.question;
                self.question |= rule.grammar.marker == Some(Marker::Question);
                let precedence = if rule.grammar.form == Form::Utterance {
                    0
                } else {
                    FRAME_POWER + u8::from(rule.grammar.takes[0] != Kind::Proposition)
                };
                let mut arguments = Vec::new();
                for expected in &rule.grammar.takes {
                    arguments.push(self.expression(*expected, precedence, false)?.0);
                }
                self.question = previous_question;
                if rule.grammar.marker == Some(Marker::Question) {
                    let body = &arguments[0];
                    let queries = body.question_values(root).count();
                    if queries > 1 && self.direct_question_slots(body) != queries {
                        return Err(self.error_at(start,
                            "A question with more than one requested value needs one predicate and its optional time slot."));
                    }
                }
                arguments
            }
            Form::Quantifier => self.quantifier(rule)?,
            _ => {
                return Err(self.error_at(
                    self.pos - 1,
                    "This word needs its first argument before it.",
                ));
            }
        };
        Ok((Meaning::word(root, arguments), kind))
    }

    fn direct_question_slots(&self, body: &Meaning) -> usize {
        let Meaning::Word { root, arguments } = body else {
            return 0;
        };
        let word = self.language.word(root);
        match word.grammar.marker {
            Some(Marker::Past | Marker::Future) => self.direct_question_slots(&arguments[0]),
            Some(Marker::TimeAnchor) => {
                self.direct_question_slots(&arguments[0])
                    + usize::from(matches!(arguments[1], Meaning::QuestionValue { .. }))
            }
            _ if word.english.exact.verb.is_some() => arguments
                .iter()
                .filter(|value| matches!(value, Meaning::QuestionValue { .. }))
                .count(),
            _ => 0,
        }
    }

    fn quantifier(&mut self, rule: &Word) -> Result<Vec<Meaning>, Error> {
        let mut arguments = Vec::new();
        if rule.grammar.takes.len() == 2 {
            arguments.push(self.expression(Kind::Count, FRAME_POWER + 1, false)?.0);
        }
        let label =
            if let Some(Token::Name(name)) = self.tokens.get(self.pos).map(|entry| &entry.token) {
                if self
                    .binders
                    .iter()
                    .any(|(label, _)| label.as_ref() == Some(name))
                {
                    return Err(self.error(format!(
                        "The label `{name}` is already bound in this scope."
                    )));
                }
                self.pos += 1;
                Some(name.clone())
            } else {
                None
            };
        let (restriction, kind) = if label.is_some()
            && self.word() != Some(&self.language.syntax.group[0])
        {
            let Some((root, word)) = self.word().and_then(|token| self.language.lookup(token))
            else {
                return Err(
                    self.error("A named quantifier needs a class predicate or a grouped body.")
                );
            };
            let [kind] = word.grammar.takes.as_slice() else {
                return Err(self.error("A quantifier class must describe one value."));
            };
            if !word.grammar.class {
                return Err(self.error("Use a class predicate such as `per`, `temp`, or `grad`."));
            }
            self.pos += 1;
            (Some(root.to_owned()), *kind)
        } else {
            (None, Kind::Entity)
        };
        self.binders.push((label.clone(), kind));
        if self.word() == Some(&self.language.syntax.group[0]) {
            let body = self
                .expression(Kind::Proposition, FRAME_POWER + 1, false)?
                .0;
            arguments.push(match label {
                Some(name) => Meaning::Binding {
                    name,
                    restriction,
                    body: Box::new(body),
                },
                None => body,
            });
        } else {
            if label.is_some() {
                return Err(self.error("A named quantifier needs a grouped body."));
            }
            let Some((restriction_root, restriction)) =
                self.word().and_then(|word| self.language.lookup(word))
            else {
                return Err(self.error(
                    "A quantifier needs a restriction such as `per` or an explicit `ki … ku` body.",
                ));
            };
            if restriction.grammar.form != Form::Frame
                || restriction.grammar.takes.as_slice() != [Kind::Entity]
                || restriction.grammar.result != Kind::Proposition
            {
                return Err(self.error("This restriction must describe one entity."));
            }
            self.pos += 1;
            let body = self.expression_from_bound_entity()?;
            arguments.push(Meaning::word(
                self.language
                    .marker(if rule.grammar.marker == Some(Marker::Universal) {
                        Marker::Implication
                    } else {
                        Marker::Conjunction
                    }),
                vec![
                    Meaning::word(restriction_root, vec![Meaning::BoundEntity]),
                    body,
                ],
            ));
        }
        self.binders.pop();
        Ok(arguments)
    }

    fn expression_from_bound_entity(&mut self) -> Result<Meaning, Error> {
        let Some((root, rule)) = self.word().and_then(|word| self.language.lookup(word)) else {
            return Err(self.error("A quantifier needs a predicate after its restriction."));
        };
        if !rule.has_entity_subject() {
            return Err(self.error("A quantifier predicate must start with an entity slot."));
        }
        self.pos += 1;
        self.frame(root, rule, Meaning::BoundEntity)
    }

    fn number(&mut self, exact: String, start: usize) -> (Meaning, Kind) {
        let start = self.tokens[start].span.start;
        let end = self.tokens[self.pos - 1].span.end;
        self.numbers.push(start..end);
        (Meaning::Number { exact }, Kind::Number)
    }

    fn spoken_number(&mut self) -> Result<String, Error> {
        let mut text = String::new();
        let syntax = &self.language.syntax;
        while let Some(token) = self.word() {
            match token {
                word if word == syntax.decimal => text.push('.'),
                word if word == syntax.minus && text.is_empty() => text.push('-'),
                _ => match syntax.digit(token) {
                    Some(digit) => text.push(char::from(b'0' + digit)),
                    None => break,
                },
            }
            self.pos += 1;
        }
        if self.word() != Some(&syntax.number[1]) {
            return Err(self.error(format!("Close the number with `{}`.", syntax.number[1])));
        }
        self.pos += 1;
        let exact = normalize_number(&text).ok_or_else(|| {
            self.error("An exact number needs digits and at most one decimal point.")
        })?;
        Ok(exact)
    }

    fn conversational_number(&mut self) -> Result<String, Error> {
        let syntax = &self.language.syntax;
        let negative = self.word() == Some(&syntax.minus);
        if negative || self.word() == Some(&syntax.plus) {
            self.pos += 1;
        }
        let mut last_exponent = None;
        let mut integer = String::new();
        while let Some(exponent) = self
            .word()
            .and_then(|word| syntax.magnitudes.get(word))
            .copied()
        {
            if last_exponent.is_some_and(|previous| previous <= exponent) {
                return Err(self.error("Number magnitudes must go from largest to smallest."));
            }
            self.pos += 1;
            let group = self
                .number_coefficient()?
                .filter(|digit| *digit > 0)
                .ok_or_else(|| self.error("The magnitude needs a nonzero coefficient."))?;
            if let Some(previous) = last_exponent {
                integer.push_str(&format!(
                    "{group:0width$}",
                    width = (previous - exponent) as usize
                ));
            } else {
                integer.push_str(&group.to_string());
            }
            last_exponent = Some(exponent);
        }
        if let Some(exponent) = last_exponent {
            let units = self.number_coefficient()?.unwrap_or_default();
            integer.push_str(&format!("{units:0width$}", width = exponent as usize));
        } else {
            let value = self
                .number_coefficient()?
                .ok_or_else(|| self.error("The number needs a coefficient."))?;
            integer = value.to_string();
        }
        if self.word() == Some(&syntax.decimal) {
            self.pos += 1;
            integer.push('.');
            while let Some(value) = self.word().and_then(|word| syntax.digit(word)) {
                integer.push(char::from(b'0' + value));
                self.pos += 1;
            }
        }
        if negative {
            integer.insert(0, '-');
        }
        normalize_number(&integer)
            .ok_or_else(|| self.error("The decimal mark needs at least one following digit."))
    }

    fn number_coefficient(&mut self) -> Result<Option<u16>, Error> {
        let syntax = &self.language.syntax;
        let start = self.pos;
        let mut value = 0;
        for (marker, scale) in [(&syntax.hundreds, 100), (&syntax.tens, 10)] {
            if self.word() == Some(marker) {
                self.pos += 1;
                let digit = self
                    .word()
                    .and_then(|word| syntax.digit(word))
                    .filter(|digit| *digit > 0)
                    .ok_or_else(|| {
                        self.error("A decimal place needs a digit from one through nine.")
                    })?;
                self.pos += 1;
                value += u16::from(digit) * scale;
            }
        }
        if let Some(digit) = self.word().and_then(|word| syntax.digit(word))
            && (value == 0 || digit != 0)
        {
            self.pos += 1;
            value += u16::from(digit);
        }
        Ok((self.pos != start).then_some(value))
    }

    fn spoken_calendar(&mut self) -> Result<(Meaning, Kind), Error> {
        let mut text = String::new();
        let syntax = &self.language.syntax;
        while self.word() != Some(&syntax.calendar[1]) {
            let part = self.word().ok_or_else(|| {
                self.error(format!(
                    "Close a valid calendar value with `{}`.",
                    syntax.calendar[1]
                ))
            })?;
            if let Some(digit) = syntax.digit(part) {
                text.push(char::from(b'0' + digit));
            } else if let Some((mark, _)) =
                syntax.calendar_marks.iter().find(|(_, name)| *name == part)
            {
                text.push(mark.to_ascii_lowercase());
            } else if let Some(digits) = syntax
                .unpack_digits(part)
                .filter(|digits| digits.len() == 2)
            {
                text.push_str(&digits);
            } else {
                return Err(self.error(format!("Invalid calendar word `{part}`.")));
            }
            self.pos += 1;
        }
        self.pos += 1;
        let value = temporal(&text).ok_or_else(|| self.error("Invalid calendar value."))?;
        let interval = value.contains('/');
        Ok((Meaning::Temporal { value, interval }, temporal_kind(&text)))
    }

    fn calendar_digits(&self, word: &str) -> Option<String> {
        if !self.spoken && !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some(word.to_owned());
        }
        if let Some(digit) = self.language.syntax.digit(word) {
            return Some(digit.to_string());
        }
        self.language.syntax.unpack_digits(word)
    }

    fn take_calendar_digits(&mut self) -> Result<String, Error> {
        let digits = self
            .word()
            .and_then(|word| self.calendar_digits(word))
            .ok_or_else(|| self.error("Expected a calendar number."))?;
        self.pos += 1;
        Ok(digits)
    }

    fn calendar_start(
        &self,
        word: &str,
        following: Option<&str>,
        calendar: &super::NamedCalendar,
    ) -> bool {
        word == calendar.day_unit
            || self
                .language
                .lookup(word)
                .is_some_and(|(_, entry)| entry.grammar.day_offset.is_some())
            || self.calendar_digits(word).is_some()
                && following.is_some_and(|month| calendar.months.iter().any(|name| name == month))
    }

    fn named_calendar(
        &mut self,
        first_day: &str,
        calendar: &super::NamedCalendar,
    ) -> Result<(Meaning, Kind), Error> {
        let start = self.named_endpoint(first_day, calendar)?;
        if self.word() != Some(&calendar.until) {
            let kind = match &start {
                Meaning::Temporal { interval: true, .. } | Meaning::RelativeInterval { .. } => {
                    Kind::Interval
                }
                _ if self.language.is_instant(&start) => Kind::Instant,
                _ => Kind::Temporal,
            };
            return Ok((start, kind));
        }
        self.pos += 1;
        let day = self
            .word()
            .ok_or_else(|| self.error("An interval needs an ending date."))?
            .to_owned();
        self.pos += 1;
        let end = self.named_endpoint(&day, calendar)?;
        self.calendar_interval(start, end)
    }

    fn calendar_interval(&self, start: Meaning, end: Meaning) -> Result<(Meaning, Kind), Error> {
        match (&start, &end) {
            (
                Meaning::Temporal {
                    value: first,
                    interval: false,
                },
                Meaning::Temporal {
                    value: last,
                    interval: false,
                },
            ) => {
                if first.ends_with('Z') != last.ends_with('Z') {
                    return Err(self
                        .error("Both endpoints need the same choice of local or explicit time."));
                }
                let at_start = |value: &str| {
                    if value.contains('T') {
                        value.to_owned()
                    } else {
                        format!("{value}T00:00:00")
                    }
                };
                let (first, last) = (at_start(first), at_start(last));
                if first >= last {
                    return Err(self.error("The end of the interval must follow its start."));
                }
                Ok((
                    Meaning::Temporal {
                        value: format!("{first}/{last}"),
                        interval: true,
                    },
                    Kind::Interval,
                ))
            }
            (
                Meaning::RelativeTime {
                    days: first,
                    clock: first_clock,
                    offset_minutes: first_offset,
                },
                Meaning::RelativeTime {
                    days: last,
                    clock: last_clock,
                    offset_minutes: last_offset,
                },
            ) => {
                if first_offset != last_offset {
                    return Err(self.error("Both relative endpoints must use the same UTC offset."));
                }
                if (first, first_clock.as_deref().unwrap_or("00:00:00"))
                    >= (last, last_clock.as_deref().unwrap_or("00:00:00"))
                {
                    return Err(self.error("The end of the interval must follow its start."));
                }
                Ok((
                    Meaning::RelativeInterval {
                        start: Box::new(start),
                        end: Box::new(end),
                    },
                    Kind::Interval,
                ))
            }
            _ => {
                Err(self
                    .error("An interval needs either two calendar dates or two relative dates."))
            }
        }
    }

    fn named_endpoint(
        &mut self,
        first: &str,
        calendar: &super::NamedCalendar,
    ) -> Result<Meaning, Error> {
        let relative = if first == calendar.day_unit {
            Some(self.day_offset()?)
        } else {
            self.language
                .lookup(first)
                .and_then(|(_, word)| word.grammar.day_offset)
        };
        if let Some(days) = relative {
            if self.word() == Some(&calendar.clock) {
                let (start, end, offset_minutes) = self.clock_span(calendar)?;
                let point = |clock| Meaning::RelativeTime {
                    days,
                    clock: Some(clock),
                    offset_minutes,
                };
                let start = point(start);
                if let Some(end) = end {
                    return self
                        .calendar_interval(start, point(end))
                        .map(|(value, _)| value);
                }
                return Ok(start);
            }
            return Ok(Meaning::RelativeTime {
                days,
                clock: None,
                offset_minutes: None,
            });
        }
        let day = self
            .calendar_digits(first)
            .filter(|num| num.len() <= 2)
            .and_then(|num| num.parse::<u8>().ok())
            .ok_or_else(|| self.error("Invalid day of month."))?;
        let month = calendar
            .months
            .iter()
            .position(|name| Some(name.as_str()) == self.word())
            .ok_or_else(|| self.error("Expected a month name after the day."))?
            + 1;
        self.pos += 1;
        let mut year = self.take_calendar_digits()?;
        while self.spoken && year.len() < 4 {
            year.push_str(&self.take_calendar_digits()?);
        }
        let date = temporal_endpoint(&format!("{year}-{month:02}-{day:02}"))
            .ok_or_else(|| self.error("Invalid calendar date."))?;
        if self.word() == Some(&calendar.clock) {
            let (start, end, offset) = self.clock_span(calendar)?;
            let point = |clock: &str| {
                offset
                    .map_or_else(
                        || Some(format!("{date}T{clock}")),
                        |offset| utc_instant(&date, clock, offset),
                    )
                    .map(|value| Meaning::Temporal {
                        value,
                        interval: false,
                    })
                    .ok_or_else(|| self.error("The UTC date is out of range."))
            };
            let start = point(&start)?;
            if let Some(end) = end {
                return self
                    .calendar_interval(start, point(&end)?)
                    .map(|(value, _)| value);
            }
            return Ok(start);
        }
        Ok(Meaning::Temporal {
            value: date,
            interval: false,
        })
    }

    fn day_offset(&mut self) -> Result<i16, Error> {
        let syntax = &self.language.syntax;
        let offset = if self.spoken {
            let negative = self.word() == Some(&syntax.minus);
            if !negative && self.word() != Some(&syntax.plus) {
                return Err(self.error("Say plus or minus before the day count."));
            }
            self.pos += 1;
            let number = self.take_calendar_digits()?.parse::<i16>().ok();
            number.map(|amount| if negative { -amount } else { amount })
        } else {
            let offset = self
                .word()
                .filter(|word| word.starts_with(['+', '-']))
                .and_then(|word| word.parse::<i16>().ok());
            self.pos += 1;
            offset
        };
        offset
            .filter(|days| *days != 0 && days.unsigned_abs() <= 9999)
            .ok_or_else(|| self.error("Give a signed day offset such as di -3 or di +4."))
    }

    fn clock_span(
        &mut self,
        calendar: &super::NamedCalendar,
    ) -> Result<(String, Option<String>, Option<i16>), Error> {
        self.pos += 1;
        let start = self.clock_value()?;
        let word_at_offset = |offset| {
            self.tokens
                .get(self.pos + offset)
                .and_then(LocatedToken::word)
        };
        let end = if self.word() == Some(&calendar.until)
            && word_at_offset(1)
                .is_none_or(|word| !self.calendar_start(word, word_at_offset(2), calendar))
        {
            self.pos += 1;
            Some(self.clock_value()?)
        } else {
            None
        };
        let offset = self.clock_zone()?;
        Ok((start, end, offset))
    }

    fn clock_value(&mut self) -> Result<String, Error> {
        if self.spoken {
            let hour = self.take_calendar_digits()?;
            let minute = self.take_calendar_digits()?;
            let seconds = if self
                .word()
                .is_some_and(|word| self.calendar_digits(word).is_some())
            {
                Some(self.take_calendar_digits()?)
            } else {
                None
            };
            clock_time(&hour, &minute, seconds.as_deref())
        } else {
            let source = self
                .word()
                .ok_or_else(|| self.error("Expected a clock time such as 8:30."))?
                .to_owned();
            self.pos += 1;
            let mut parts = source.split(':');
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some(hour), Some(minute), seconds, None) => clock_time(hour, minute, seconds),
                _ => None,
            }
        }
        .ok_or_else(|| self.error("Invalid clock time. Use 24-hour time such as 8:30."))
    }

    fn clock_zone(&mut self) -> Result<Option<i16>, Error> {
        let syntax = &self.language.syntax;
        let marker = &syntax.calendar_marks[&'Z'];
        let Some(zone) = self.word() else {
            return Ok(None);
        };
        let offset = if self.spoken && zone == marker {
            self.pos += 1;
            let negative = self.word() == Some(&syntax.minus);
            if negative || self.word() == Some(&syntax.plus) {
                self.pos += 1;
                let hours = self.take_calendar_digits()?;
                let minutes = self.take_calendar_digits()?;
                parse_utc_offset(&hours, &minutes, negative)
            } else {
                Some(0)
            }
        } else if !self.spoken
            && let Some(suffix) = zone.strip_prefix(marker)
        {
            let offset = if suffix.is_empty() {
                Some(0)
            } else {
                suffix.strip_prefix(['+', '-']).and_then(|unsigned| {
                    let (hours, minutes) = unsigned.split_once(':').unwrap_or((unsigned, "00"));
                    parse_utc_offset(hours, minutes, suffix.starts_with('-'))
                })
            };
            self.pos += 1;
            offset
        } else {
            return Ok(None);
        };
        offset
            .map(Some)
            .ok_or_else(|| self.error("Use a valid offset such as utu+3."))
    }
}

fn parse_utc_offset(hours: &str, minutes: &str, negative: bool) -> Option<i16> {
    if hours.is_empty()
        || hours.len() > 2
        || minutes.len() != 2
        || ![hours, minutes]
            .iter()
            .all(|part| part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return None;
    }
    let hours: i16 = hours.parse().ok()?;
    let minutes: i16 = minutes.parse().ok()?;
    let offset = hours * 60 + minutes;
    (minutes < 60 && offset <= 14 * 60).then_some(if negative { -offset } else { offset })
}

fn utc_instant(date: &str, clock: &str, offset: i16) -> Option<String> {
    let [year, month, day] = date.split('-').collect::<Vec<_>>().try_into().ok()?;
    let [hour, minute, seconds] = clock.split(':').collect::<Vec<_>>().try_into().ok()?;
    let total = hour.parse::<i16>().ok()? * 60 + minute.parse::<i16>().ok()? - offset;
    let (mut year, mut month, mut day) = (
        year.parse::<u32>().ok()?,
        month.parse::<usize>().ok()?,
        day.parse::<u32>().ok()?,
    );
    if total < 0 {
        if day > 1 {
            day -= 1;
        } else {
            if month == 1 {
                year = year.checked_sub(1)?;
                month = 12;
            } else {
                month -= 1;
            }
            day = days_in_month(year, month)?;
        }
    } else if total >= 1440 {
        if day < days_in_month(year, month)? {
            day += 1;
        } else {
            day = 1;
            if month == 12 {
                year += 1;
                month = 1;
            } else {
                month += 1;
            }
        }
    }
    let clock = total.rem_euclid(1440);
    (year <= 9999).then(|| {
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{seconds}Z",
            clock / 60,
            clock % 60
        )
    })
}

fn clock_time(hour: &str, minute: &str, seconds: Option<&str>) -> Option<String> {
    let seconds = seconds.unwrap_or("00");
    if hour.is_empty()
        || hour.len() > 2
        || minute.len() > 2
        || seconds.len() > 2
        || [hour, minute, seconds]
            .into_iter()
            .any(|part| !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return None;
    }
    let [hour, minute, seconds] = [
        hour.parse::<u8>().ok()?,
        minute.parse::<u8>().ok()?,
        seconds.parse::<u8>().ok()?,
    ];
    (hour <= 23 && minute <= 59 && seconds <= 59)
        .then(|| format!("{hour:02}:{minute:02}:{seconds:02}"))
}

fn temporal_kind(text: &str) -> Kind {
    if text.contains('/') {
        Kind::Interval
    } else if text.contains('t') {
        Kind::Instant
    } else {
        Kind::Temporal
    }
}

fn normalize_number(text: &str) -> Option<String> {
    let (negative, unsigned) = if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else {
        (false, text)
    };
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !fraction.bytes().all(|c| c.is_ascii_digit())
        || unsigned.ends_with('.')
    {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let fraction = fraction.trim_end_matches('0');
    let sign = if negative && (whole != "0" || !fraction.is_empty()) {
        "-"
    } else {
        ""
    };
    Some(if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    })
}

fn temporal(text: &str) -> Option<String> {
    if let Some((start, end)) = text.split_once('/') {
        let start = temporal_endpoint(start)?;
        let end = temporal_endpoint(end)?;
        return (start.contains('T') && end.contains('T') && start < end)
            .then(|| format!("{start}/{end}"));
    }
    temporal_endpoint(text)
}

fn temporal_endpoint(text: &str) -> Option<String> {
    let (date, time) = text
        .split_once('t')
        .map_or((text, None), |(date, time)| (date, Some(time)));
    if date.len() != 10 {
        return None;
    }
    let [year, month, day] = date.split('-').collect::<Vec<_>>().try_into().ok()?;
    if year.len() != 4
        || month.len() != 2
        || day.len() != 2
        || !date.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    {
        return None;
    }
    let year: u32 = year.parse().ok()?;
    let month: usize = month.parse().ok()?;
    let day: u32 = day.parse().ok()?;
    if day == 0 || day > days_in_month(year, month)? {
        return None;
    }
    if let Some(time) = time {
        let time = time.strip_suffix('z')?;
        if time.len() != 8 {
            return None;
        }
        let [hour, min, sec] = time.split(':').collect::<Vec<_>>().try_into().ok()?;
        if [hour, min, sec]
            .into_iter()
            .any(|part| part.len() != 2 || !part.bytes().all(|c| c.is_ascii_digit()))
            || hour.parse::<u8>().ok()? > 23
            || min.parse::<u8>().ok()? > 59
            || sec.parse::<u8>().ok()? > 59
        {
            return None;
        }
        return Some(format!("{date}T{time}Z"));
    }
    Some(date.into())
}

fn days_in_month(year: u32, month: usize) -> Option<u32> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = [
        0,
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    days.get(month).copied()
}
