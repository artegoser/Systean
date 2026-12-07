use super::spelling::capitalize;
use super::{Error, Form, Kind, Language, Marker, Meaning, Word};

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

pub(super) fn translate(language: &Language, meaning: &Meaning) -> String {
    let result = Translator {
        language,
        bound: "they",
        query_label: None,
    }
    .render(meaning, Mode::Statement);
    if let Some(terminal) = language.sentence_end(meaning) {
        format!("{}{terminal}", capitalize(&result))
    } else {
        result
    }
}

struct Translator<'a> {
    language: &'a Language,
    bound: &'a str,
    query_label: Option<&'a str>,
}

impl Translator<'_> {
    fn render(&self, meaning: &Meaning, mode: Mode) -> String {
        match meaning {
            Meaning::Name { name } => name
                .split('-')
                .map(capitalize)
                .collect::<Vec<_>>()
                .join(" "),
            Meaning::Text { text } if !text.contains(['“', '”']) => format!("“{text}”"),
            Meaning::Text { text } if !text.contains(['‘', '’']) => format!("‘{text}’"),
            Meaning::Text { text } => super::spelling::quote(text),
            Meaning::Number { exact } => exact.clone(),
            Meaning::Temporal { value, interval } => {
                if *interval {
                    let (start, end) = value.split_once('/').expect("interval has two endpoints");
                    format!(
                        "the period from {} to {}",
                        english_time(start),
                        english_time(end)
                    )
                } else {
                    english_time(value)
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
                    Some(Marker::Question) => self.question(&arguments[0]),
                    Some(Marker::Negation) if matches!(mode, Mode::Question) => format!(
                        "is it false that {}",
                        self.render(&arguments[0], Mode::Statement)
                    ),
                    Some(Marker::Negation) if matches!(mode, Mode::Statement) => {
                        self.render(&arguments[0], Mode::Negative)
                    }
                    Some(Marker::Negation) => qualify(self.render(meaning, Mode::Statement), mode),
                    Some(Marker::TimeAnchor) => self.anchored(&arguments[0], &arguments[1], mode),
                    Some(Marker::Command | Marker::Request)
                        if has_addressee_subject(self.language, &arguments[0]) =>
                    {
                        let command = self.render(&arguments[0], Mode::Command);
                        if word.marker == Some(Marker::Request) {
                            format!("please {command}")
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
                        expand(&word.english, |index| self.object(&arguments[index]), unit)
                    }
                    _ => {
                        let operand = |index: usize| {
                            let arg = &arguments[index];
                            if word.form == Form::Infix {
                                self.grouped_clause(arg, Mode::Statement)
                            } else {
                                self.object(arg)
                            }
                        };
                        qualify(expand(&word.english, operand, "a"), mode)
                    }
                }
            }
        }
    }

    fn question(&self, meaning: &Meaning) -> String {
        let Some(kind) = meaning.question_values().next() else {
            return self.render(meaning, Mode::Question);
        };
        let direct = if let Meaning::Word { root, arguments } = meaning {
            let word = self.language.word(root);
            let slot = arguments
                .iter()
                .position(|argument| matches!(argument, Meaning::QuestionValue { .. }));
            word.verb.is_some() && slot.is_some()
                || word.marker == Some(Marker::TimeAnchor) && slot == Some(1)
        } else {
            false
        };
        if direct {
            return self.render(meaning, Mode::Question);
        }
        let label = match kind {
            Kind::Entity => "entity",
            Kind::Number | Kind::Count => "number",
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
        format!(
            "for which {label} is the following true: {}",
            context.render(meaning, Mode::Statement)
        )
    }

    fn object(&self, argument: &Meaning) -> String {
        if self.language.has_marker(argument, Marker::Speaker) {
            "me".into()
        } else {
            self.render(argument, Mode::Statement)
        }
    }

    fn anchored(&self, statement: &Meaning, time: &Meaning, mode: Mode) -> String {
        if matches!(mode, Mode::Negative) {
            return qualify(self.anchored(statement, time, Mode::Statement), mode);
        }
        if matches!(time, Meaning::QuestionValue { .. }) && matches!(mode, Mode::Question) {
            return format!("when {}", self.render(statement, Mode::Question));
        }
        let statement = self.grouped_clause(statement, mode);
        if self.language.has_marker(time, Marker::Now) {
            return format!("{statement} now");
        }
        let preposition = match time {
            Meaning::Temporal { interval: true, .. } => "during",
            Meaning::Temporal { value, .. } if value.contains('T') => "at",
            Meaning::Temporal { .. } => "on",
            _ => "at",
        };
        format!("{statement} {preposition} {}", self.object(time))
    }

    fn clause(&self, word: &Word, args: &[Meaning], mode: Mode) -> String {
        let subject = self.render(&args[0], Mode::Statement);
        let person = if self.language.has_marker(&args[0], Marker::Speaker) {
            Person::First
        } else if self.language.has_marker(&args[0], Marker::Addressee) || subject == "they" {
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
        let mut preverb = String::new();
        let mut degree_tail = String::new();
        let mut strength = "a";
        let has_strength_phrase = body.contains("{strength}");
        if word.takes.last() == Some(&Kind::Intensity) {
            match args.last().expect("required intensity") {
                Meaning::Number { exact } => degree_tail = format!(" (intensity {exact})"),
                Meaning::QuestionValue { .. } => {}
                value @ Meaning::Word { root, .. }
                    if self.language.word(root).result == Kind::Intensity =>
                {
                    let level = self.language.word(root);
                    if has_strength_phrase {
                        strength = level
                            .strength
                            .as_deref()
                            .expect("validated degree has a strength phrase");
                    } else {
                        preverb = format!("{} ", self.render(value, Mode::Statement));
                    }
                }
                value => {
                    degree_tail = format!(
                        " at an intensity of {}",
                        self.render(value, Mode::Statement)
                    )
                }
            }
        }
        let complement = expand(
            body,
            |index| {
                if Some(index) == question_slot {
                    String::new()
                } else {
                    self.object(&args[index])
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
        let phrase = match inflection_mode {
            Mode::Command => format!("{preverb}{stem}{transformed}{degree_tail}"),
            Mode::Negative if stem == "be" => format!(
                "{subject} {verb} not {preverb}{}{degree_tail}",
                transformed.trim_start()
            ),
            Mode::Negative => {
                format!("{subject} {auxiliary} not {preverb}{stem}{transformed}{degree_tail}")
            }
            Mode::Statement if stem == "be" => format!(
                "{subject} {verb} {preverb}{}{degree_tail}",
                transformed.trim_start()
            ),
            Mode::Statement => format!("{subject} {preverb}{verb}{transformed}{degree_tail}"),
            Mode::Question if stem == "be" => format!("{verb} {subject}{transformed}{degree_tail}"),
            Mode::Question => {
                format!("{auxiliary} {subject} {preverb}{stem}{transformed}{degree_tail}")
            }
        };
        if let Some(index) = question_slot.filter(|&index| index != 0) {
            format!(
                "{} {phrase}",
                capitalize(&self.render(&args[index], Mode::Statement))
            )
        } else {
            phrase
        }
    }

    fn coordination(&self, word: &Word, args: &[Meaning], mode: Mode) -> String {
        let left = self.grouped_clause(&args[0], Mode::Statement);
        let right = self.grouped_clause(&args[1], Mode::Statement);
        let coordinator = &word.gloss;
        let coordinated = format!("{left} {coordinator} {right}");
        if matches!(mode, Mode::Statement) {
            coordinated
        } else {
            qualify(format!("({coordinated})"), mode)
        }
    }

    fn grouped_clause(&self, meaning: &Meaning, mode: Mode) -> String {
        let text = self.render(meaning, mode);
        if matches!(mode, Mode::Statement)
            && matches!(meaning, Meaning::Word { root, .. } if self.language.word(root).form == Form::Infix)
        {
            format!("({text})")
        } else {
            text
        }
    }

    fn quantifier(&self, word: &Word, args: &[Meaning], mode: Mode) -> String {
        let body = args.last().expect("validated quantifier");
        let universal = word.marker == Some(Marker::Universal);
        let counted = word.takes.len() == 2;
        let quantifier = if counted {
            format!("{} {}", word.gloss, self.object(&args[0]))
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
            let predicate = context.render(&arguments[1], Mode::Statement);
            if let Some(predicate) = predicate
                .strip_prefix(bound)
                .filter(|suffix| suffix.starts_with(' '))
            {
                format!("{quantifier} {noun}{predicate}")
            } else {
                format!("{quantifier} {noun} satisfies this condition: {predicate}")
            }
        } else if universal {
            format!(
                "for every entity, {}",
                context.render(body, Mode::Statement)
            )
        } else {
            let (verb, noun) = if plural {
                ("are", "entities")
            } else {
                ("is", "entity")
            };
            format!(
                "there {verb} {quantifier} {noun} for which {}",
                context.render(body, Mode::Statement)
            )
        };
        qualify(text, mode)
    }
}

fn qualify(expression: String, mode: Mode) -> String {
    match mode {
        Mode::Statement => expression,
        Mode::Question => format!("is it true that {expression}"),
        Mode::Negative => format!("it is not true that {expression}"),
        Mode::Command => format!("make sure that {expression}"),
    }
}

fn question_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Entity => "who or what",
        Kind::Temporal | Kind::Instant | Kind::Interval => "what time",
        Kind::Number | Kind::Count => "what number",
        Kind::Probability => "what probability",
        Kind::Intensity => "how strongly",
        _ => "what",
    }
}

fn has_addressee_subject(language: &Language, expression: &Meaning) -> bool {
    matches!(expression, Meaning::Word { root, arguments } if language.word(root).verb.is_some()
        && arguments.first().is_some_and(|argument| language.has_marker(argument, Marker::Addressee)))
}

fn expand(template: &str, mut argument: impl FnMut(usize) -> String, strength: &str) -> String {
    let mut result = String::new();
    let mut remaining = template;
    while let Some((head, tail)) = remaining.split_once('{') {
        let (slot, rest) = tail.split_once('}').expect("validated template");
        result.push_str(head);
        if matches!(slot, "strength" | "unit") {
            result.push_str(strength);
        } else {
            let value = argument(slot.parse().expect("validated slot"));
            if value.is_empty() && result.ends_with(' ') && rest.starts_with(' ') {
                result.pop();
            }
            result.push_str(&value);
        }
        remaining = rest;
    }
    result.push_str(remaining);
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
