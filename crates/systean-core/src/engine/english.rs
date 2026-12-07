use std::collections::HashMap;

use super::phrase::{Owner, Phrase, phrase};
use super::spelling::format_name;
use super::{Error, Form, Kind, Language, Marker, Meaning, TextReference, Word};

pub(super) fn validate_template(root: &str, word: &Word) -> Result<(), Error> {
    if word.verb.is_some() && (word.form != Form::Frame || !word.english.starts_with("{0} {verb}"))
    {
        return Err(Error::new(format!(
            "The English clause for `{root}` must start with `{{0}} {{verb}}`."
        )));
    }
    let mut remaining = word.english.as_str();
    let mut slots = vec![false; word.takes.len()];
    let mut verb = false;
    let mut unit = false;
    while let Some((head, tail)) = remaining.split_once('{') {
        let Some((slot, rest)) = tail.split_once('}') else {
            return Err(Error::new(format!(
                "Unclosed English placeholder in `{root}`."
            )));
        };
        let valid = if slot == "verb" {
            !std::mem::replace(&mut verb, true)
                && word.verb.as_ref().is_some_and(|verb| !verb.is_empty())
        } else if slot == "strength" {
            word.takes.last() == Some(&Kind::Intensity) && word.verb.is_some()
        } else if slot == "unit" {
            !std::mem::replace(&mut unit, true) && word.result == Kind::Measure
        } else if let Ok(index) = slot.parse::<usize>() {
            slots.get_mut(index).map(|seen| *seen = true).is_some()
        } else {
            false
        };
        if !valid || head.contains('}') {
            return Err(Error::new(format!(
                "Invalid English placeholder `{{{slot}}}` in `{root}`."
            )));
        }
        remaining = rest;
    }
    let implicit_slot = word.takes.last() == Some(&Kind::Intensity);
    if implicit_slot {
        *slots.last_mut().expect("intensity slot") = true;
    }
    if remaining.contains('}')
        || word.result == Kind::Measure && !unit
        || slots.contains(&false)
            && !matches!(
                word.marker,
                Some(Marker::Question | Marker::Negation | Marker::Universal)
            )
    {
        return Err(Error::new(format!(
            "Incomplete English template for `{root}`."
        )));
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Mode {
    Statement,
    Question,
    Negative,
    Command,
}

pub(super) fn translate(
    language: &Language,
    meaning: &Meaning,
    references: &HashMap<Owner, TextReference>,
) -> Phrase {
    let result = Translator {
        language,
        references,
        bound: "they",
        query_label: None,
        operator: None,
    }
    .render(meaning, Mode::Statement);
    if let Some(terminal) = language.sentence_end(meaning) {
        let ending = Phrase::from(terminal.to_string());
        let ending = if terminal == '.' {
            ending
        } else {
            ending.tag(meaning)
        };
        phrase!(result.capitalize(), ending)
    } else {
        result
    }
}

struct Translator<'a> {
    language: &'a Language,
    references: &'a HashMap<Owner, TextReference>,
    bound: &'a str,
    query_label: Option<&'a str>,
    operator: Option<Owner>,
}

impl Translator<'_> {
    fn render(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        let rendered = match meaning {
            Meaning::Name { name } => format_name(name, " ").into(),
            Meaning::Text { text } if !text.contains(['“', '”']) => format!("“{text}”").into(),
            Meaning::Text { text } if !text.contains(['‘', '’']) => format!("‘{text}’").into(),
            Meaning::Text { text } => super::spelling::quote(text).into(),
            Meaning::Number { exact } => exact.into(),
            Meaning::Temporal { value, interval } => {
                if *interval {
                    let (start, end) = value.split_once('/').expect("interval has two endpoints");
                    format!(
                        "the period from {} to {}",
                        english_time(start),
                        english_time(end)
                    )
                    .into()
                } else {
                    english_time(value).into()
                }
            }
            Meaning::BoundEntity => self.bound.into(),
            Meaning::QuestionValue { kind } => self
                .query_label
                .unwrap_or_else(|| question_word(*kind))
                .into(),
            Meaning::Word { root, arguments } => {
                let word = self.language.word(root);
                match word.marker {
                    Some(Marker::Question) => self.for_operator(meaning).question(&arguments[0]),
                    Some(Marker::Negation) if matches!(mode, Mode::Question) => phrase!(
                        self.operator_text("is it "),
                        "false that ",
                        self.render(&arguments[0], Mode::Statement)
                    ),
                    Some(Marker::Negation) if matches!(mode, Mode::Statement) => self
                        .for_operator(meaning)
                        .render(&arguments[0], Mode::Negative),
                    Some(Marker::Negation) => {
                        self.qualify(self.render(meaning, Mode::Statement), mode)
                    }
                    Some(Marker::TimeAnchor) => self.anchored(&arguments[0], &arguments[1], mode),
                    Some(Marker::DiscourseEntity)
                        if let Some(name) = self
                            .references
                            .get(&meaning.into())
                            .and_then(|reference| reference.name.as_ref()) =>
                    {
                        name.into()
                    }
                    Some(Marker::Command | Marker::Request)
                        if has_addressee_subject(self.language, &arguments[0]) =>
                    {
                        let command = self.render(&arguments[0], Mode::Command);
                        if word.marker == Some(Marker::Request) {
                            phrase!("please ", command)
                        } else {
                            command
                        }
                    }
                    Some(Marker::Conjunction | Marker::Disjunction) => {
                        self.coordination(word, arguments, mode)
                    }
                    _ if word.form == Form::Quantifier => self.quantifier(word, arguments, mode),
                    _ if word.verb.is_some() && word.form == Form::Frame => {
                        self.clause(word, arguments, mode)
                    }
                    _ if word.result == Kind::Measure => {
                        let singular = matches!(&arguments[0], Meaning::Number { exact } if exact == "1" || exact == "-1");
                        let unit = if singular {
                            &word.gloss
                        } else {
                            word.plural.as_ref().expect("validated unit plural")
                        };
                        expand(
                            &word.english,
                            |index| self.object(&arguments[index]),
                            unit.into(),
                        )
                    }
                    _ => {
                        let operand = |index: usize| {
                            let Some(arg) = arguments.get(index) else {
                                let degree = self
                                    .language
                                    .omitted_intensity(word, arguments.len())
                                    .expect("only a final intensity may be omitted");
                                return self.object(degree).text.into();
                            };
                            if word.form == Form::Infix {
                                self.grouped_clause(arg, Mode::Statement)
                            } else {
                                self.object(arg)
                            }
                        };
                        self.qualify(expand(&word.english, operand, "a".into()), mode)
                    }
                }
            }
        };
        rendered.tag(meaning)
    }

    fn for_operator(&self, node: &Meaning) -> Self {
        Self {
            operator: Some(node.into()),
            ..*self
        }
    }

    fn operator_text(&self, text: &str) -> Phrase {
        let phrase = Phrase::from(text);
        if let Some(owner) = self.operator {
            phrase.tag(owner)
        } else {
            phrase
        }
    }

    fn question(&self, meaning: &Meaning) -> Phrase {
        let Some(kind) = meaning.question_values().next() else {
            return self.render(meaning, Mode::Question);
        };
        if self.has_direct_question_slot(meaning) {
            return self.render(meaning, Mode::Question);
        }
        let label = match kind {
            Kind::Entity => "entity",
            Kind::Number | Kind::Count | Kind::StatementIndex | Kind::MentionIndex => "number",
            Kind::Probability => "probability",
            Kind::Intensity => "intensity",
            Kind::Temporal | Kind::Instant => "time",
            Kind::Interval => "time interval",
            Kind::Text => "text",
            _ => "value",
        };
        let placeholder = format!("that {label}");
        let context = Translator {
            query_label: Some(&placeholder),
            ..*self
        };
        phrase!(
            format!("for which {label} is the following true: "),
            context.render(meaning, Mode::Statement)
        )
    }

    fn has_direct_question_slot(&self, meaning: &Meaning) -> bool {
        let Meaning::Word { root, arguments } = meaning else {
            return false;
        };
        let word = self.language.word(root);
        if word.marker == Some(Marker::TimeAnchor) {
            matches!(&arguments[1], Meaning::QuestionValue { .. })
                || self.has_direct_question_slot(&arguments[0])
        } else {
            word.verb.is_some()
                && arguments
                    .iter()
                    .any(|arg| matches!(arg, Meaning::QuestionValue { .. }))
        }
    }

    fn object(&self, argument: &Meaning) -> Phrase {
        if self.language.has_marker(argument, Marker::Speaker) {
            Phrase::from("me").tag(argument)
        } else if matches!(argument, Meaning::BoundEntity) && self.bound == "they" {
            Phrase::from("them").tag(argument)
        } else {
            self.render(argument, Mode::Statement)
        }
    }

    fn anchored(&self, statement: &Meaning, time: &Meaning, mode: Mode) -> Phrase {
        if matches!(mode, Mode::Negative) {
            return self.qualify(self.anchored(statement, time, Mode::Statement), mode);
        }
        if matches!(time, Meaning::QuestionValue { .. }) && matches!(mode, Mode::Question) {
            return phrase!(
                Phrase::from("when").tag(time),
                " ",
                self.render(statement, Mode::Question)
            );
        }
        let statement = self.grouped_clause(statement, mode);
        if self.language.has_marker(time, Marker::Now) {
            return phrase!(statement, " ", self.object(time));
        }
        let preposition = match time {
            Meaning::Temporal { interval: true, .. } => "during",
            Meaning::Temporal { value, .. } if value.contains('T') => "at",
            Meaning::Temporal { .. } => "on",
            _ => "at",
        };
        phrase!(statement, " ", preposition, " ", self.object(time))
    }

    fn clause(&self, word: &Word, args: &[Meaning], mode: Mode) -> Phrase {
        let subject = self.render(&args[0], Mode::Statement);
        let subject = if let Meaning::Word { root, .. } = &args[0]
            && let result = self.language.word(root).result
            && result != Kind::Any
            && Kind::Proposition.accepts(result)
        {
            phrase!("the fact that ", subject)
        } else {
            subject
        };
        let person = if self.language.has_marker(&args[0], Marker::Speaker) {
            Person::First
        } else if self.language.has_marker(&args[0], Marker::Addressee) || subject.text == "they" {
            Person::Second
        } else {
            Person::Third
        };
        let stem = word.verb.as_deref().expect("validated verb");
        let verb = inflect(stem, person);
        let auxiliary = if matches!(person, Person::Third) {
            "does"
        } else {
            "do"
        };
        let body = word
            .english
            .strip_prefix("{0} {verb}")
            .expect("frame translation starts with subject and verb");
        let question_slot = if matches!(mode, Mode::Question) {
            args.iter()
                .position(|value| matches!(value, Meaning::QuestionValue { .. }))
        } else {
            None
        };
        let mut preverb = Phrase::default();
        let mut degree_tail = Phrase::default();
        let mut strength = Phrase::from("a");
        let has_strength_phrase = body.contains("{strength}");
        let omitted_intensity = self.language.omitted_intensity(word, args.len());
        if word.takes.last() == Some(&Kind::Intensity) {
            let stated_intensity = args.get(word.takes.len() - 1);
            match stated_intensity.or(omitted_intensity).expect("intensity") {
                value @ Meaning::Number { .. } => {
                    degree_tail = phrase!(" (intensity ", self.render(value, Mode::Statement), ")")
                }
                Meaning::QuestionValue { .. } => {}
                value @ Meaning::Word { root, .. }
                    if self.language.word(root).result == Kind::Intensity =>
                {
                    let level = self.language.word(root);
                    let mut degree = if has_strength_phrase {
                        Phrase::from(
                            level
                                .strength
                                .as_deref()
                                .expect("validated degree has a strength phrase"),
                        )
                    } else {
                        Phrase::from(&level.english)
                    };
                    if stated_intensity.is_some() {
                        degree = degree.tag(value);
                    }
                    if has_strength_phrase {
                        strength = degree;
                    } else {
                        preverb = phrase!(degree, " ");
                    }
                }
                value => {
                    degree_tail =
                        phrase!(" at an intensity of ", self.render(value, Mode::Statement));
                }
            }
        }
        let complement = expand(
            body,
            |index| {
                if Some(index) == question_slot {
                    Phrase::default()
                } else {
                    args.get(index).map_or_else(
                        || {
                            self.object(omitted_intensity.expect("intensity"))
                                .text
                                .into()
                        },
                        |argument| self.object(argument),
                    )
                }
            },
            strength,
        );
        let transformed = complement.trim_end();
        let inflection_mode = if question_slot == Some(0) {
            Mode::Statement
        } else {
            mode
        };
        let clause = match inflection_mode {
            Mode::Command => phrase!(preverb, stem, transformed, degree_tail),
            Mode::Negative if stem == "be" => phrase!(
                subject,
                " ",
                verb,
                " ",
                self.operator_text("not"),
                " ",
                preverb,
                transformed.trim(),
                degree_tail
            ),
            Mode::Negative => phrase!(
                subject,
                " ",
                self.operator_text(auxiliary),
                " ",
                self.operator_text("not"),
                " ",
                preverb,
                stem,
                transformed,
                degree_tail
            ),
            Mode::Statement if stem == "be" => phrase!(
                subject,
                " ",
                verb,
                " ",
                preverb,
                transformed.trim(),
                degree_tail
            ),
            Mode::Statement => phrase!(subject, " ", preverb, verb, transformed, degree_tail),
            Mode::Question if stem == "be" => {
                let predicate = phrase!(" ", preverb, transformed.trim()).trim_end();
                phrase!(verb, " ", subject, predicate, degree_tail)
            }
            Mode::Question => phrase!(
                self.operator_text(auxiliary),
                " ",
                subject,
                " ",
                preverb,
                stem,
                transformed,
                degree_tail
            ),
        };
        if let Some(index) = question_slot.filter(|&index| index != 0) {
            phrase!(
                self.render(&args[index], Mode::Statement).capitalize(),
                " ",
                clause
            )
        } else {
            clause
        }
    }

    fn coordination(&self, word: &Word, args: &[Meaning], mode: Mode) -> Phrase {
        let left = self.grouped_clause(&args[0], Mode::Statement);
        let right = self.grouped_clause(&args[1], Mode::Statement);
        let coordinator = &word.gloss;
        let coordinated = phrase!(left, " ", coordinator, " ", right);
        if matches!(mode, Mode::Statement) {
            coordinated
        } else {
            self.qualify(phrase!("(", coordinated, ")"), mode)
        }
    }

    fn grouped_clause(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        let text = self.render(meaning, mode);
        if matches!(mode, Mode::Statement)
            && matches!(meaning, Meaning::Word { root, .. } if self.language.word(root).form == Form::Infix)
        {
            phrase!("(", text, ")")
        } else {
            text
        }
    }

    fn quantifier(&self, word: &Word, args: &[Meaning], mode: Mode) -> Phrase {
        let body = args.last().expect("validated quantifier");
        let universal = word.marker == Some(Marker::Universal);
        let counted = word.takes.len() == 2;
        let quantifier = if counted {
            phrase!(&word.gloss, " ", self.object(&args[0]))
        } else if universal {
            "every".into()
        } else {
            "at least one".into()
        };
        let plural = counted && !matches!(&args[0], Meaning::Number { exact } if exact == "1");
        let bound = if plural { "they" } else { "that entity" };
        let context = Translator { bound, ..*self };
        let combiner = self.language.marker(if universal {
            Marker::Implication
        } else {
            Marker::Conjunction
        });
        let text = if let Meaning::Word { root, arguments } = body
            && root == combiner
            && let Meaning::Word {
                root: restriction,
                arguments: subjects,
            } = &arguments[0]
            && subjects == &[Meaning::BoundEntity]
            && let Some(plural_noun) = self.language.word(restriction).plural.as_ref()
        {
            let noun = if plural {
                plural_noun
            } else {
                &self.language.word(restriction).gloss
            };
            let noun = Phrase::from(noun).tag(&arguments[0]);
            let predicate = context.render(&arguments[1], Mode::Statement);
            if predicate
                .text
                .strip_prefix(bound)
                .is_some_and(|suffix| suffix.starts_with(' '))
            {
                phrase!(quantifier, " ", noun, predicate.suffix(bound.len()))
            } else {
                let agrees = if plural { "satisfy" } else { "satisfies" };
                phrase!(
                    quantifier,
                    " ",
                    noun,
                    " ",
                    agrees,
                    " this condition: ",
                    predicate
                )
            }
        } else if universal {
            phrase!("for every entity, ", context.render(body, Mode::Statement))
        } else {
            let (verb, noun) = if plural {
                ("are", "entities")
            } else {
                ("is", "entity")
            };
            phrase!(
                format!("there {verb} "),
                quantifier,
                format!(" {noun} for which "),
                context.render(body, Mode::Statement)
            )
        };
        self.qualify(text, mode)
    }

    fn qualify(&self, expression: Phrase, mode: Mode) -> Phrase {
        let prefix = match mode {
            Mode::Statement => return expression,
            Mode::Question => "is it true that ",
            Mode::Negative => "it is not true that ",
            Mode::Command => "make sure that ",
        };
        phrase!(self.operator_text(prefix), expression)
    }
}

fn question_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Entity => "who or what",
        Kind::Temporal | Kind::Instant | Kind::Interval => "what time",
        Kind::Number | Kind::Count | Kind::StatementIndex | Kind::MentionIndex => "what number",
        Kind::Probability => "what probability",
        Kind::Intensity => "how strongly",
        _ => "what",
    }
}

fn has_addressee_subject(language: &Language, expression: &Meaning) -> bool {
    let Meaning::Word { root, arguments } = expression else {
        return false;
    };
    let word = language.word(root);
    if word.marker == Some(Marker::TimeAnchor) {
        has_addressee_subject(language, &arguments[0])
    } else {
        word.verb.is_some()
            && arguments
                .first()
                .is_some_and(|arg| language.has_marker(arg, Marker::Addressee))
    }
}

fn expand(template: &str, mut argument: impl FnMut(usize) -> Phrase, strength: Phrase) -> Phrase {
    let mut result = Phrase::default();
    let mut remaining = template;
    while let Some((head, tail)) = remaining.split_once('{') {
        let (slot, rest) = tail.split_once('}').expect("validated template");
        result.push(head);
        if matches!(slot, "strength" | "unit") {
            result.push(strength.clone());
        } else {
            let value = argument(slot.parse().expect("validated slot"));
            if value.text.is_empty() && result.text.ends_with(' ') && rest.starts_with(' ') {
                result.text.pop();
            }
            result.push(value);
        }
        remaining = rest;
    }
    result.push(remaining);
    result
}

#[derive(Clone, Copy)]
enum Person {
    First,
    Second,
    Third,
}

fn inflect(verb: &str, person: Person) -> String {
    if verb == "be" {
        return match person {
            Person::First => "am",
            Person::Second => "are",
            Person::Third => "is",
        }
        .into();
    }
    if !matches!(person, Person::Third) {
        return verb.into();
    }
    match verb {
        "have" => "has".into(),
        "do" => "does".into(),
        "go" => "goes".into(),
        _ if ["s", "x", "z", "sh", "ch"]
            .iter()
            .any(|ending| verb.ends_with(ending)) =>
        {
            format!("{verb}es")
        }
        _ if let Some(stem) = verb.strip_suffix('y')
            && stem.ends_with(|ch: char| ch.is_ascii_alphabetic() && !"aeiou".contains(ch)) =>
        {
            format!("{stem}ies")
        }
        _ => format!("{verb}s"),
    }
}

fn english_time(value: &str) -> String {
    let mut parts = value.split(['-', 'T', 'Z']);
    let year = parts.next().expect("year");
    let month: usize = parts
        .next()
        .expect("month")
        .parse()
        .expect("validated month");
    let day = parts.next().expect("day").trim_start_matches('0');
    let names = [
        "",
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let date = format!("{} {day}, {year}", names[month]);
    if let Some(time) = parts.next() {
        let time = time.strip_suffix(":00").unwrap_or(time);
        format!("{time} UTC on {date}")
    } else {
        date
    }
}
