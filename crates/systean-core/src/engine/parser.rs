use std::{collections::HashMap, ops::Range};

use super::spelling::{LocatedToken, Token};
use super::{Error, FRAME_POWER, Form, Kind, Language, Marker, Meaning, Word};

const MAX_NESTING: usize = 96;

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
        binder: false,
        question: false,
        spoken,
        numbers: Vec::new(),
        conjunctions: HashMap::new(),
    };
    if tokens.is_empty() {
        return Err(Error::new("Enter a Systean expression.".into()));
    }
    if tokens.len() > 1024 {
        return Err(Error::new(
            "A sentence may contain at most 1024 words.".into(),
        ));
    }
    let (mut meaning, kind) = parser.expression(Kind::Any, 0, true)?;
    if kind == Kind::Any {
        return Err(parser.error("A standalone expression needs a definite type."));
    }
    if let Some(Token::End(mark)) = parser.tokens.get(parser.pos).map(|entry| &entry.token) {
        if *mark == '?' && !language.has_marker(&meaning, Marker::Question) {
            let question = language.surface(language.marker(Marker::Question));
            return Err(parser.error(format!("A question must start with `{question}`.")).with_guidance(
                "Missing question marker",
                format!("Start the sentence with {question} to ask a question, or use a period for a statement."),
                [],
            ));
        }
        if *mark == '!'
            && ![Marker::Command, Marker::Request, Marker::Expression]
                .into_iter()
                .any(|marker| language.has_marker(&meaning, marker))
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
    if meaning.question_values().nth(1).is_some() {
        return Err(Error::new(format!(
            "Use exactly one `{}` in a value question.",
            language.syntax.question_value
        )));
    }
    check_arguments(
        language,
        &mut meaning,
        Kind::Any,
        &mut parser.numbers.into_iter(),
    )?;
    Ok(Parsed {
        meaning,
        conjunctions: parser.conjunctions,
    })
}

fn check_arguments(
    language: &Language,
    meaning: &mut Meaning,
    expected: Kind,
    numbers: &mut impl Iterator<Item = Range<usize>>,
) -> Result<(), Error> {
    match meaning {
        Meaning::Word { root, arguments } => {
            let word = language.word(root);
            if word.result == Kind::Any && expected == Kind::Any {
                return Err(Error::new(format!(
                    "`{root}` needs a position that determines its type."
                )));
            }
            for (argument, &kind) in arguments.iter_mut().zip(&word.takes) {
                check_arguments(language, argument, kind, numbers)?;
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
    binder: bool,
    question: bool,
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
                        rule.form == Form::Infix && rule.takes == [Kind::Proposition; 2]
                    });
                let instruction = if actual == Some(Kind::Entity) {
                    "You have a subject here. Add a predicate to make it a complete clause."
                } else {
                    "Put a complete clause here, with a predicate and its arguments."
                };
                let help = connector.map_or_else(
                    || instruction.to_owned(),
                    |(root, _)| {
                        format!(
                            "{} joins two clauses. {instruction}",
                            self.language.surface(root)
                        )
                    },
                );
                let predicate = |word: &Word| {
                    word.form == Form::Frame
                        && word.takes == [Kind::Entity]
                        && Kind::Proposition.accepts(word.result)
                };
                let example = self
                    .language
                    .words
                    .get_key_value("viv")
                    .filter(|(_, word)| predicate(word))
                    .or_else(|| self.language.words.iter().find(|(_, word)| predicate(word)))
                    .map(|(root, _)| {
                        format!(
                            "{} {}",
                            self.language.surface(self.language.marker(Marker::Speaker)),
                            self.language.surface(root)
                        )
                    });
                return error.with_guidance("Complete the clause", help, example);
            }
            Kind::Entity => (
                "Use a name or a pronoun for the person, thing, or group in this slot.",
                Some(
                    self.language
                        .surface(self.language.marker(Marker::Addressee))
                        .to_owned(),
                ),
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
            Kind::Temporal | Kind::Instant => (
                "Use a date or time for this slot.",
                Some("2028-02-29".into()),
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
        if self.depth == MAX_NESTING {
            return Err(self.error("This expression is nested too deeply."));
        }
        self.depth += 1;
        let result = self.expression_inner(expected, min, outer);
        self.depth -= 1;
        result
    }

    fn expression_inner(
        &mut self,
        expected: Kind,
        min: u8,
        outer: bool,
    ) -> Result<(Meaning, Kind), Error> {
        let start = self.pos;
        let (mut value, mut kind) = self.atom(expected, outer)?;
        let mut frame_used = false;
        while let Some((root, rule)) = self.word().and_then(|token| self.language.lookup(token)) {
            if rule.form == Form::Frame
                && !frame_used
                && min <= FRAME_POWER
                && rule.takes[0].accepts(kind)
            {
                if self.spoken && rule.symbol.as_deref() == self.word() {
                    return Err(self.error(format!(
                        "Pronounce the full word for `{}`.",
                        self.word().expect("measurement symbol")
                    )));
                }
                self.pos += 1;
                value = self.frame(root, rule, value)?;
                kind = rule.result;
                frame_used = true;
                continue;
            }
            if rule.marker == Some(Marker::Negation) && !frame_used && min <= FRAME_POWER {
                let negation = root;
                let next = self.tokens.get(self.pos + 1).and_then(LocatedToken::word);
                if let Some((root, rule)) = next.and_then(|word| self.language.lookup(word))
                    && rule.form == Form::Frame
                    && rule.takes[0].accepts(kind)
                    && Kind::Proposition.accepts(rule.result)
                {
                    self.pos += 2;
                    value = Meaning::word(negation, vec![self.frame(root, rule, value)?]);
                    kind = Kind::Proposition;
                    frame_used = true;
                    continue;
                }
            }
            if !matches!(rule.form, Form::Infix | Form::UtteranceInfix)
                || rule.precedence < min
                || !rule.takes[0].accepts(kind)
                || (rule.form == Form::UtteranceInfix && !outer)
            {
                break;
            }
            let connector = self.pos;
            self.pos += 1;
            let right = self
                .expression(rule.takes[1], rule.precedence + 1, false)?
                .0;
            let arguments = vec![value, right];
            if rule.marker == Some(Marker::Conjunction) {
                self.conjunctions.insert(
                    arguments.as_ptr(),
                    [
                        self.tokens[start].span.start..self.tokens[connector - 1].span.end,
                        self.tokens[connector + 1].span.start..self.tokens[self.pos - 1].span.end,
                    ],
                );
            }
            value = Meaning::word(root, arguments);
            kind = rule.result;
            frame_used = true;
        }
        if !expected.accepts(kind) {
            let error = self.error_at(start, format!("Expected {expected:?}; found {kind:?}."));
            return Err(self.expected_error(error, expected, Some(kind), start));
        }
        Ok((value, kind))
    }

    fn frame(&mut self, root: &str, rule: &Word, first: Meaning) -> Result<Meaning, Error> {
        let mut arguments = vec![first];
        for &kind in &rule.takes[1..] {
            if self
                .language
                .omitted_intensity(rule, arguments.len())
                .is_some()
                && self.at_frame_boundary(rule.result)
            {
                break;
            }
            arguments.push(
                self.expression(
                    kind,
                    FRAME_POWER + u8::from(kind != Kind::Proposition),
                    false,
                )?
                .0,
            );
        }
        Ok(Meaning::word(root, arguments))
    }

    fn at_frame_boundary(&self, result: Kind) -> bool {
        match self.tokens.get(self.pos).map(|entry| &entry.token) {
            None | Some(Token::End(_)) => true,
            Some(Token::Word(word)) => {
                word == &self.language.syntax.group[1]
                    || self.language.lookup(word).is_some_and(|(_, next)| {
                        matches!(next.form, Form::Infix | Form::UtteranceInfix)
                            && next.takes[0].accepts(result)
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
                let value = self.expression(Kind::Any, 0, false)?;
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
                .is_some_and(|(_, word)| word.marker == Some(Marker::Name)) =>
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
                .is_some_and(|(_, word)| word.marker == Some(Marker::Reference)) =>
            {
                if self.binder {
                    return Ok((Meaning::BoundEntity, Kind::Entity));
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
        let Some((root, rule)) = self.language.lookup(text) else {
            return Err(self.error_at(self.pos - 1, "Unknown word.").with_guidance(
                "Unknown word",
                "Check the spelling, or look up the word you need in the dictionary.",
                [],
            ));
        };
        let kind = if rule.result == Kind::Any {
            expected
        } else {
            rule.result
        };
        let arguments = match rule.form {
            Form::Value => Vec::new(),
            Form::Prefix | Form::Utterance if rule.form != Form::Utterance || outer => {
                let previous_question = self.question;
                self.question |= rule.marker == Some(Marker::Question);
                let precedence = if rule.form == Form::Utterance {
                    0
                } else {
                    FRAME_POWER + u8::from(rule.takes[0] != Kind::Proposition)
                };
                let mut arguments = Vec::new();
                for expected in &rule.takes {
                    arguments.push(self.expression(*expected, precedence, false)?.0);
                }
                self.question = previous_question;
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

    fn quantifier(&mut self, rule: &Word) -> Result<Vec<Meaning>, Error> {
        let mut arguments = Vec::new();
        if rule.takes.len() == 2 {
            arguments.push(self.expression(Kind::Count, FRAME_POWER + 1, false)?.0);
        }
        let previous_binder = std::mem::replace(&mut self.binder, true);
        if self.word() == Some(&self.language.syntax.group[0]) {
            arguments.push(
                self.expression(Kind::Proposition, FRAME_POWER + 1, false)?
                    .0,
            );
        } else {
            let Some((restriction_root, restriction)) =
                self.word().and_then(|word| self.language.lookup(word))
            else {
                return Err(self.error(
                    "A quantifier needs a restriction such as `per` or an explicit `ki … ku` body.",
                ));
            };
            if restriction.form != Form::Frame
                || restriction.takes.as_slice() != [Kind::Entity]
                || restriction.result != Kind::Proposition
            {
                return Err(self.error("This restriction must describe one entity."));
            }
            self.pos += 1;
            let body = self.expression_from_bound_entity()?;
            arguments.push(Meaning::word(
                self.language
                    .marker(if rule.marker == Some(Marker::Universal) {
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
        self.binder = previous_binder;
        Ok(arguments)
    }

    fn expression_from_bound_entity(&mut self) -> Result<Meaning, Error> {
        let Some((root, rule)) = self.word().and_then(|word| self.language.lookup(word)) else {
            return Err(self.error("A quantifier needs a predicate after its restriction."));
        };
        if rule.form != Form::Frame
            || rule.takes[0] != Kind::Entity
            || !Kind::Proposition.accepts(rule.result)
        {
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
            let part = self
                .word()
                .and_then(|word| {
                    syntax
                        .digit(word)
                        .map(|digit| char::from(b'0' + digit))
                        .or_else(|| {
                            syntax.calendar_marks.iter().find_map(|(mark, name)| {
                                (name == word).then_some(mark.to_ascii_lowercase())
                            })
                        })
                })
                .ok_or_else(|| {
                    self.error(format!(
                        "Close a valid calendar value with `{}`.",
                        syntax.calendar[1]
                    ))
                })?;
            text.push(part);
            self.pos += 1;
        }
        self.pos += 1;
        let value = temporal(&text).ok_or_else(|| self.error("Invalid calendar value."))?;
        let interval = value.contains('/');
        Ok((Meaning::Temporal { value, interval }, temporal_kind(&text)))
    }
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
    if day == 0 || day > *days.get(month)? {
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
