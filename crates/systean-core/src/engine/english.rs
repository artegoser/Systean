use std::collections::HashMap;

use super::discourse::{Discourse, EnglishStyle, RelativeTarget, ResolvedReference};
use super::phrase::{Owner, Phrase, phrase};
use super::spelling::{clock_label, format_name, zone_label};
use super::{Error, Form, Infinitive, Kind, Language, Marker, Meaning, TimePosition, Word};

fn without_last_participant(word: &Word) -> Option<&str> {
    let template = word.english.exact.template.as_str();
    if word.grammar.takes.len() == 2 && word.grammar.place_slot == Some(1) {
        return template
            .strip_suffix(" at {1}")
            .filter(|main| !main.contains("{1}"));
    }
    let (main, prep) = template.strip_suffix(" {2}")?.rsplit_once(' ')?;
    (word.grammar.takes.len() == 3
        && matches!(prep, "to" | "from" | "on" | "at" | "in" | "into")
        && main.contains("{1}")
        && !main.contains("{2}"))
    .then_some(main)
}

pub(super) fn validate_template(root: &str, word: &Word) -> Result<(), Error> {
    if let Some(natural) = &word.english.natural {
        if word.english.exact.verb.is_none()
            || natural.verb.is_none()
            || word.grammar.optional_last
            || word.infinitive_control().is_some()
        {
            return Err(Error::new(format!(
                "Invalid alternative English frame for `{root}`."
            )));
        }
        let mut alternative = word.clone();
        alternative.english.natural = None;
        alternative.english.exact = natural.clone();
        validate_template(root, &alternative)?;
    }
    if let Some(phase) = word.english.general.phase_verb.as_deref()
        && (!word.grammar.occurrence
            || word.grammar.form != Form::Prefix
            || word.grammar.takes != [Kind::Proposition]
            || !matches!(
                phase,
                "start" | "stop" | "continue" | "finish" | "break off"
            ))
    {
        return Err(Error::new(format!("Invalid phase verb for `{root}`.")));
    }
    if word.grammar.optional_last
        && (!word.grammar.occurrence
            || !word.has_entity_subject()
            || word.english.exact.verb.is_none()
            || word.english.general.action_link.is_some()
            || !word.grammar.takes.iter().all(|kind| kind.is_entity())
            || without_last_participant(word).is_none())
    {
        return Err(Error::new(format!(
            "Invalid optional participant for `{root}`."
        )));
    }
    if let Some(link) = &word.english.general.action_link
        && (word.english.exact.verb.is_none()
            || word.grammar.class
            || word.grammar.takes != [Kind::Entity, Kind::Entity]
            || word.grammar.infinitive.is_some()
            || word.grammar.result != Kind::Proposition
            || link.trim() != link
            || link.contains(['{', '}'])
            || !(link == "to" || link.ends_with(" to")))
    {
        return Err(Error::new(format!("Invalid action link for `{root}`.")));
    }
    let plain_entity = word.grammar.form == Form::Value
        && word.grammar.result == Kind::Entity
        && word.grammar.marker.is_none()
        && word.grammar.relative_to.is_none()
        && !word.grammar.unresolved
        && word.grammar.roles.is_empty();
    if let Some(locative) = &word.english.general.locative
        && (!plain_entity
            || word.english.general.plural_pronoun.is_some()
            || locative.trim().is_empty()
            || locative.contains(['{', '}']))
    {
        return Err(Error::new(format!("Invalid locative for `{root}`.")));
    }
    if let Some(index) = word.grammar.place_slot
        && (index == 0
            || word.english.exact.verb.is_none()
            || word.grammar.takes.get(index) != Some(&Kind::Entity)
            || !["at", "to"].iter().any(|prep| {
                word.english
                    .exact
                    .template
                    .contains(&format!(" {prep} {{{index}}}"))
            }))
    {
        return Err(Error::new(format!("Invalid place slot for `{root}`.")));
    }
    if let Some(pronoun) = &word.english.general.subject_possessive
        && (!word.is_entity_class() || !matches!(pronoun.as_str(), "his" | "her"))
    {
        return Err(Error::new(format!(
            "Invalid subject possessive for `{root}`."
        )));
    }
    if let Some(forms) = &word.english.general.plural_pronoun
        && (!plain_entity
            || [&forms.object, &forms.possessive, &forms.reflexive]
                .iter()
                .any(|s| s.trim().is_empty() || s.contains(['{', '}'])))
    {
        return Err(Error::new(format!("Invalid plural pronoun for `{root}`.")));
    }
    if let Some(control) = word.grammar.infinitive {
        let valid = match word.grammar.takes.as_slice() {
            [Kind::Entity, Kind::Entity, Kind::Proposition] => {
                matches!(control, Infinitive::Subject | Infinitive::Object)
            }
            [Kind::Entity, Kind::Proposition] => !matches!(control, Infinitive::Object),
            _ => false,
        };
        if word.english.exact.verb.is_none() || !valid {
            return Err(Error::new(format!(
                "Invalid infinitive frame for `{root}`."
            )));
        }
    }
    let possessed_noun = word
        .english
        .exact
        .template
        .strip_prefix("{0} {verb} {possessive} ")
        .is_some_and(|noun| !noun.trim().is_empty() && !noun.contains(['{', '}']));
    if word.grammar.class && word.english.general.plural.is_none()
        || word.english.general.plural.as_ref().is_some_and(|plural| {
            plural.trim().is_empty()
                || plural.contains(['{', '}'])
                || !(word.grammar.class || word.grammar.result == Kind::Measure || possessed_noun)
        })
    {
        return Err(Error::new(format!(
            "Missing or invalid English plural for `{root}`."
        )));
    }
    if word.english.general.bare_plural && word.english.general.bare.is_none() {
        return Err(Error::new(format!(
            "Missing English bare noun for `{root}`."
        )));
    }
    if let Some(bare) = &word.english.general.bare
        && (!word.is_entity_class()
            || word.is_relation()
            || bare.trim().is_empty()
            || bare.contains(['{', '}']))
    {
        return Err(Error::new(format!(
            "Invalid English bare noun for `{root}`."
        )));
    }
    if word.grammar.class && word.class_noun(false).is_none() {
        return Err(Error::new(format!(
            "The English class predicate for `{root}` needs a noun phrase after `{{0}} {{verb}}`, such as `a person`."
        )));
    }
    if word.english.exact.verb.is_some()
        && (word.grammar.form != Form::Frame
            || !word.english.exact.template.starts_with("{0} {verb}"))
    {
        return Err(Error::new(format!(
            "The English clause for `{root}` must start with `{{0}} {{verb}}`."
        )));
    }
    if word
        .english
        .exact
        .past
        .as_ref()
        .is_some_and(|past| past.trim().is_empty() || word.english.exact.verb.is_none())
    {
        return Err(Error::new(format!(
            "Invalid English past form in `{root}`."
        )));
    }
    let mut remaining = word.english.exact.template.as_str();
    let mut slots = vec![false; word.grammar.takes.len()];
    if let Some(forms) = &word.english.general.count_noun
        && (forms.iter().any(|form| form.trim().is_empty())
            || word.grammar.form != Form::Frame
            || word
                .grammar
                .takes
                .iter()
                .filter(|kind| matches!(kind, Kind::Number | Kind::Count))
                .count()
                != 1
            || matches!(word.grammar.takes.first(), Some(Kind::Number | Kind::Count)))
    {
        return Err(Error::new(format!("Invalid counted noun for `{root}`.")));
    }
    if let Some(index) = word.currency_slot() {
        if word.english.exact.verb.is_none() {
            return Err(Error::new(format!("Invalid unit source for `{root}`.")));
        }
        slots[index] = true;
    }
    if let Some(forms) = &word.english.general.currency_unit
        && (forms.iter().any(|form| form.trim().is_empty()) || !word.is_currency_unit())
    {
        return Err(Error::new(format!("Invalid currency units for `{root}`.")));
    }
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
                && word
                    .english
                    .exact
                    .verb
                    .as_ref()
                    .is_some_and(|verb| !verb.is_empty())
        } else if slot == "possessive" {
            word.english.exact.verb.is_some() && word.grammar.takes.first() == Some(&Kind::Entity)
        } else if slot == "adverb" {
            word.takes_degree()
                && word.english.exact.verb.is_some()
                && word.grammar.takes.len() == 2
                && word
                    .english
                    .exact
                    .template
                    .starts_with("{0} {verb} {adverb} ")
                && !rest.trim().is_empty()
                && !rest.contains('{')
        } else if matches!(slot, "strength" | "degree") {
            word.takes_degree() && word.english.exact.verb.is_some()
        } else if slot == "unit" {
            !std::mem::replace(&mut unit, true) && word.grammar.result == Kind::Measure
        } else if let Ok(index) = slot.parse::<usize>() {
            Some(index) != word.currency_slot()
                && slots.get_mut(index).map(|seen| *seen = true).is_some()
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
    if word.takes_degree() {
        *slots.last_mut().expect("intensity slot") = true;
    }
    if remaining.contains('}')
        || word.grammar.result == Kind::Measure && !unit
        || slots.contains(&false)
            && !matches!(
                word.grammar.marker,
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
    IndirectQuestion,
    Negative,
    Command,
}

#[derive(Clone, Copy)]
enum Tense {
    Present,
    Past,
    Future,
    FutureSubordinate,
    Hypothetical,
    Conditional,
}

pub(super) fn translate(
    language: &Language,
    meaning: &Meaning,
    references: &HashMap<Owner, ResolvedReference>,
    discourse: &Discourse<'_>,
) -> Phrase {
    let result = Translator {
        language,
        references,
        natural: discourse.style == EnglishStyle::Natural,
        pronouns: &discourse.pronouns,
        subject_name: None,
        bound: Bound::Singular("entity", None),
        action_possessive: None,
        query_label: None,
        fronted_object: None,
        operator: None,
        tense: Tense::Present,
        tense_owner: None,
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

#[derive(Clone, Copy)]
enum Bound<'a> {
    Singular(&'a str, Option<&'a str>),
    Plural,
    Named(&'a str),
}

impl Bound<'_> {
    fn subject(self) -> Phrase {
        match self {
            Self::Singular(noun, _) => phrase!("that ", noun),
            Self::Plural => "they".into(),
            Self::Named(label) => label.into(),
        }
    }
}

struct InfinitivePhrase<'a> {
    clause: &'a Meaning,
    actor: Option<&'a Meaning>,
    negative: bool,
}

struct Translator<'a> {
    natural: bool,
    pronouns: &'a HashMap<String, (usize, &'a str)>,
    subject_name: Option<&'a str>,
    language: &'a Language,
    references: &'a HashMap<Owner, ResolvedReference>,
    bound: Bound<'a>,
    action_possessive: Option<&'a str>,
    query_label: Option<&'a str>,
    fronted_object: Option<Owner>,
    operator: Option<Owner>,
    tense: Tense,
    tense_owner: Option<Owner>,
}

impl Translator<'_> {
    // Keep identifiers and exact output in the source spelling. Only names
    // in reading prose use English spellings for the sounds of this alphabet.
    fn proper_name(&self, name: &str) -> String {
        if !self.natural {
            return format_name(name, " ");
        }
        let sounds = self
            .language
            .alphabet
            .pronounce(name)
            .expect("validated name");
        let mut spelling = String::new();
        for sound in sounds.chars() {
            match sound {
                'ʐ' => spelling.push_str("zh"),
                'x' => spelling.push_str("kh"),
                'j' => spelling.push('y'),
                _ => spelling.push(sound),
            }
        }
        format_name(&spelling, " ")
    }

    fn personal(&self, term: &Meaning) -> Option<&'static str> {
        if !self.natural {
            return None;
        }
        let name = match term {
            Meaning::Word { root, .. }
                if matches!(
                    self.language.word(root).grammar.relative_to,
                    Some(RelativeTarget::Topic)
                ) =>
            {
                self.references.get(&term.into())?.proper_name()?
            }
            Meaning::Name { name } if self.subject_name == Some(name) => name.as_str(),
            _ => return None,
        };
        match self.pronouns.get(name)?.1 {
            "his" => Some("his"),
            "her" => Some("her"),
            _ => None,
        }
    }

    fn render(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        // Flat chains can be hundreds of clauses long. Keep their recursive
        // path out of the larger stack frame for individual expressions.
        if let Meaning::Word { root, arguments } = meaning
            && let word = self.language.word(root)
            && matches!(
                word.grammar.marker,
                Some(Marker::Conjunction | Marker::Disjunction)
            )
        {
            return self.coordination(word, arguments, mode).tag(meaning);
        }
        self.expression(meaning, mode)
    }

    fn expression(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        let rendered = match meaning {
            Meaning::Name { name } => self.proper_name(name).into(),
            Meaning::TimePart { root } => {
                let word = self.language.word(root);
                Phrase::from(
                    word.english
                        .general
                        .time_phrase
                        .as_deref()
                        .unwrap_or(&word.gloss),
                )
            }
            Meaning::TimeDescription { parts } => {
                let mut phrase = Phrase::default();
                let mut month = parts.as_slice();
                if let Some((period @ Meaning::TimePart { root }, rest)) = parts.split_last()
                    && self.language.word(root).grammar.time_part
                        == Some(super::TimePart::DayPeriod)
                {
                    phrase.push("one ");
                    phrase.push(self.object(period));
                    month = rest;
                }
                if !month.is_empty() {
                    if !phrase.text.is_empty() {
                        phrase.push(" ");
                    }
                    phrase.push("in ");
                    phrase.push(Phrase::join(
                        month.iter().map(|part| self.object(part)),
                        " ",
                    ));
                }
                phrase
            }
            Meaning::Modifier { root } => self
                .language
                .word(root)
                .english
                .general
                .modifier
                .as_deref()
                .expect("modifier")
                .into(),
            Meaning::ClassEntity {
                root,
                arguments,
                modifiers,
            } => self.class_noun(self.language.word(root), arguments, modifiers, None, false),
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
            Meaning::RelativeTime {
                days,
                clock,
                offset_minutes,
            } => {
                let day = self.relative_day_label(*days);
                if let Some(clock) = clock {
                    format!(
                        "{day} at {}{}",
                        clock_label(clock),
                        english_zone(*offset_minutes)
                    )
                    .into()
                } else {
                    day.into()
                }
            }
            Meaning::RelativeInterval { start, end } => format!(
                "the period from {} to {}",
                self.object(start).text,
                self.object(end).text
            )
            .into(),
            Meaning::ActionSubject => Phrase::default(),
            Meaning::BoundEntity | Meaning::BoundValue { .. } => self.bound.subject(),
            Meaning::BoundReference { name, .. } | Meaning::DiscourseReference { name } => {
                format_name(name, " ").into()
            }
            Meaning::Binding { body, .. } => self.render(body, mode),
            Meaning::QuestionValue { kind } => self
                .query_label
                .unwrap_or_else(|| question_word(*kind))
                .into(),
            Meaning::Word { root, arguments } => {
                let word = self.language.word(root);
                if self.natural
                    && matches!(mode, Mode::Statement)
                    && matches!(self.tense, Tense::Present)
                    && let [time] = arguments.as_slice()
                    && self.language.has_marker(time, Marker::Now)
                {
                    if self
                        .language
                        .syntax
                        .named_calendar
                        .as_ref()
                        .is_some_and(|calendar| calendar.months.contains(root))
                    {
                        return phrase!("it ", Phrase::from("is").tag(time), " ", &word.gloss)
                            .tag(meaning);
                    }
                    if word.grammar.time_part == Some(super::TimePart::DayPeriod)
                        && let Some(period) = &word.english.general.time_phrase
                    {
                        return phrase!("it ", Phrase::from("is").tag(time), " ", period)
                            .tag(meaning);
                    }
                }
                if let Some(forms) = &word.english.general.currency_unit
                    && let [number] = arguments.as_slice()
                {
                    let unit = &forms[usize::from(!singular_quantity(number))];
                    return phrase!(self.object(number), " ", unit).tag(meaning);
                }
                if word.grammar.relative_to.is_some()
                    && let Some(reference) = self.references.get(&meaning.into())
                    && let Some(name) = &reference.target.name
                {
                    if let Some(form) = self.personal(meaning) {
                        return Phrase::from(if form == "his" { "he" } else { "she" }).tag(meaning);
                    }
                    if let Some(raw) = reference.proper_name() {
                        return Phrase::from(self.proper_name(raw)).tag(meaning);
                    }
                    return Phrase::from(name).tag(meaning);
                }
                if let Some((phase, action, args)) = self.phase_action(word, arguments) {
                    return self
                        .clause(action, args, mode, None, Some((phase, &arguments[0])))
                        .tag(meaning);
                }
                match word.grammar.marker {
                    Some(Marker::Question) => self
                        .for_operator(meaning)
                        .question(&arguments[0], Mode::Question),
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
                    Some(Marker::Truth | Marker::Falsity) => self.qualify(
                        expand(
                            &word.english.exact.template,
                            |index| self.grouped_clause(&arguments[index], Mode::Statement),
                            "a".into(),
                        ),
                        mode,
                    ),
                    Some(Marker::TimeAnchor) => self.anchored(&arguments[0], &arguments[1], mode),
                    Some(Marker::Reason) => self.reason(meaning, word, arguments, mode),
                    Some(Marker::EventAfter) => {
                        let earlier = Translator {
                            tense: match self.tense {
                                Tense::Future => Tense::FutureSubordinate,
                                Tense::Conditional => Tense::Hypothetical,
                                _ => self.tense,
                            },
                            ..*self
                        };
                        let event = |context: &Self, arg: &Meaning| {
                            if self.language.has_marker(arg, Marker::TimeAnchor) {
                                context.render(arg, Mode::Statement)
                            } else {
                                context.grouped_clause(arg, Mode::Statement)
                            }
                        };
                        self.qualify(
                            expand(
                                &word.english.exact.template,
                                |index| {
                                    event(
                                        if index == 0 { self } else { &earlier },
                                        &arguments[index],
                                    )
                                },
                                "a".into(),
                            ),
                            mode,
                        )
                    }
                    Some(marker @ (Marker::Past | Marker::Future)) => {
                        self.tensed(meaning, &arguments[0], marker, mode)
                    }
                    Some(Marker::Counterfactual)
                        if arguments.iter().all(|arg| self.can_inflect(arg)) =>
                    {
                        let assumption = Translator {
                            tense: Tense::Hypothetical,
                            ..*self
                        };
                        let consequence = Translator {
                            tense: Tense::Conditional,
                            ..*self
                        };
                        self.qualify(
                            phrase!(
                                Phrase::from("if").tag(meaning),
                                " ",
                                assumption.render(&arguments[0], Mode::Statement),
                                ", ",
                                consequence.render(&arguments[1], Mode::Statement)
                            ),
                            mode,
                        )
                    }
                    Some(Marker::Command | Marker::Request) => {
                        self.directive(word, &arguments[0], mode)
                    }
                    _ if word.grammar.form == Form::Quantifier => {
                        self.quantifier(meaning, word, arguments, mode)
                    }
                    _ if word.english.exact.verb.is_some() && word.grammar.form == Form::Frame => {
                        self.clause(word, arguments, mode, None, None)
                    }
                    _ if word.grammar.result == Kind::Measure => {
                        let unit = if singular_quantity(&arguments[0]) {
                            &word.gloss
                        } else {
                            word.english
                                .general
                                .plural
                                .as_ref()
                                .expect("validated unit plural")
                        };
                        expand(
                            &word.english.exact.template,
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
                            if let Some(quantity) = self.counted(word, arguments, index, None) {
                                quantity
                            } else if word.grammar.form == Form::Infix {
                                self.grouped_clause(arg, Mode::Statement)
                            } else {
                                self.object(arg)
                            }
                        };
                        self.qualify(
                            expand(&word.english.exact.template, operand, "a".into()),
                            mode,
                        )
                    }
                }
            }
        };
        rendered.tag(meaning)
    }

    fn reason(&self, node: &Meaning, word: &Word, arguments: &[Meaning], mode: Mode) -> Phrase {
        let utterance = &arguments[0];
        let head = self.language.utterance_head(utterance);
        let introduction = if self.language.has_marker(head, Marker::Question) {
            "I ask because"
        } else if self.language.is_statement(head) {
            if self.natural {
                return phrase!(
                    self.render(utterance, Mode::Statement),
                    Phrase::from(", for ").tag(node),
                    self.grouped_clause(&arguments[1], Mode::Statement)
                );
            }
            "I say this because"
        } else {
            return self.qualify(
                expand(
                    &word.english.exact.template,
                    |index| self.object(&arguments[index]),
                    "a".into(),
                ),
                mode,
            );
        };
        phrase!(
            Phrase::from(introduction).tag(node),
            " ",
            self.grouped_clause(&arguments[1], Mode::Statement),
            ". ",
            self.render(utterance, Mode::Statement).capitalize()
        )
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

    fn question(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        let Some(kind) = meaning
            .question_values(self.language.marker(Marker::Question))
            .next()
        else {
            return if matches!(mode, Mode::IndirectQuestion) {
                phrase!(
                    self.operator_text("whether"),
                    " ",
                    self.render(meaning, Mode::Statement)
                )
            } else {
                self.render(meaning, mode)
            };
        };
        if self.has_direct_question_slot(meaning) {
            return self.render(meaning, mode);
        }
        if let Some((object, label)) = self.infinitive_question(meaning) {
            let context = Translator {
                fronted_object: Some(object.into()),
                ..*self
            };
            return phrase!(
                Phrase::from(label).tag(object),
                " ",
                context.render(meaning, mode)
            );
        }
        let label = match kind {
            Kind::Entity => "entity",
            Kind::Possession => "possession",
            Kind::Food => "food",
            Kind::Liquid => "liquid",
            Kind::WrittenWork => "written work",
            Kind::HealthCondition => "health condition",
            Kind::Medication => "medicine",
            Kind::DigitalContent => "item of digital content",
            Kind::Storage => "storage location",
            Kind::Money => "amount of money",
            Kind::FinancialAccount => "financial account",
            Kind::Currency => "currency",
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
        let question = if matches!(mode, Mode::IndirectQuestion) {
            format!("which {label} makes the following true: ")
        } else {
            format!("for which {label} is the following true: ")
        };
        phrase!(question, context.render(meaning, Mode::Statement))
    }

    // Only move an object out of a clause that English actually renders as
    // an infinitive. Keep the full question for finite clauses or multiple gaps.
    fn infinitive_question<'a>(&self, meaning: &'a Meaning) -> Option<(&'a Meaning, &'static str)> {
        let Meaning::Word { root, arguments } = meaning else {
            return None;
        };
        let rule = self.language.word(root);
        if rule.grammar.marker == Some(Marker::TimeAnchor)
            || (matches!(rule.grammar.marker, Some(Marker::Past | Marker::Future))
                && self.can_inflect(&arguments[0]))
        {
            return self.infinitive_question(&arguments[0]);
        }
        let mut word = rule;
        let mut args = arguments.as_slice();
        loop {
            let action = self.infinitive_phrase(word, args)?;
            (word, args) = self.language.action_frame(action.clause)?;
            if let Some(index) = args.iter().position(is_question_phrase) {
                let object @ Meaning::QuestionValue { kind } = &args[index] else {
                    return None;
                };
                if index == 0
                    || matches!(kind, Kind::Intensity | Kind::Count | Kind::Number)
                    || word.english.general.count_noun.is_some()
                    || meaning
                        .question_values(self.language.marker(Marker::Question))
                        .nth(1)
                        .is_some()
                {
                    return None;
                }
                let label = if word.grammar.place_slot == Some(index) {
                    "where"
                } else {
                    question_word(*kind)
                };
                return Some((object, label));
            }
        }
    }

    fn has_direct_question_slot(&self, meaning: &Meaning) -> bool {
        let Meaning::Word { root, arguments } = meaning else {
            return false;
        };
        let word = self.language.word(root);
        if matches!(word.grammar.marker, Some(Marker::Past | Marker::Future))
            || self.phase_action(word, arguments).is_some()
        {
            self.can_inflect(&arguments[0]) && self.has_direct_question_slot(&arguments[0])
        } else if word.grammar.marker == Some(Marker::TimeAnchor) {
            matches!(&arguments[1], Meaning::QuestionValue { .. })
                || self.has_direct_question_slot(&arguments[0])
        } else {
            word.english.exact.verb.is_some() && arguments.iter().any(is_question_phrase)
        }
    }

    fn object(&self, argument: &Meaning) -> Phrase {
        if matches!(argument, Meaning::Word { .. })
            && let Some(form) = self.personal(argument)
        {
            Phrase::from(if form == "his" { "him" } else { "her" }).tag(argument)
        } else if self.language.has_marker(argument, Marker::Speaker) {
            Phrase::from("me").tag(argument)
        } else if let Some(forms) = self.language.plural_pronoun(argument) {
            Phrase::from(&forms.object).tag(argument)
        } else if matches!(argument, Meaning::BoundEntity) && matches!(self.bound, Bound::Plural) {
            Phrase::from("them").tag(argument)
        } else {
            let context = Translator {
                tense: Tense::Present,
                tense_owner: None,
                ..*self
            };
            if self.language.has_marker(argument, Marker::Question)
                && let Meaning::Word { arguments, .. } = argument
            {
                return context
                    .for_operator(argument)
                    .question(&arguments[0], Mode::IndirectQuestion)
                    .tag(argument);
            }
            context.render(argument, Mode::Statement)
        }
    }

    fn counted(
        &self,
        word: &Word,
        args: &[Meaning],
        index: usize,
        gap: Option<usize>,
    ) -> Option<Phrase> {
        let forms = word.english.general.count_noun.as_ref()?;
        if !matches!(word.grammar.takes[index], Kind::Number | Kind::Count) {
            return None;
        }
        let number = &args[index];
        let quantity =
            if matches!(number, Meaning::QuestionValue { .. }) && self.query_label.is_none() {
                Phrase::from("how many").tag(number)
            } else {
                self.object(number)
            };
        let form = usize::from(!singular_quantity(number));
        let Some(unit) = word.currency_slot() else {
            return Some(phrase!(quantity, " ", &forms[form]));
        };
        if let Meaning::Word { root, .. } = &args[unit]
            && let Some(names) = &self.language.word(root).english.general.currency_unit
        {
            return Some(phrase!(
                quantity,
                " ",
                Phrase::from(&names[form]).tag(&args[unit])
            ));
        }
        let prefix = phrase!(quantity, " ", &forms[form], " of");
        Some(if gap == Some(unit) {
            prefix
        } else {
            phrase!(prefix, " ", self.object(&args[unit]))
        })
    }

    // A simple action can carry its subject through a phase prefix.
    // Keep the full clause for negations, groups and other scoped operands.
    fn phase_action<'a, 'b>(
        &'a self,
        word: &'a Word,
        args: &'b [Meaning],
    ) -> Option<(&'a str, &'a Word, &'b [Meaning])> {
        let phase = word.english.general.phase_verb.as_deref()?;
        let [Meaning::Word { root, arguments }] = args else {
            return None;
        };
        let action = self.language.word(root);
        (action.grammar.occurrence
            && action.english.exact.verb.is_some()
            && action.has_entity_subject())
        .then_some((phase, action, arguments))
    }

    fn can_inflect(&self, meaning: &Meaning) -> bool {
        let Meaning::Word { root, arguments } = meaning else {
            return false;
        };
        let word = self.language.word(root);
        word.english.exact.verb.is_some()
            || self.phase_action(word, arguments).is_some()
            || word.grammar.marker == Some(Marker::TimeAnchor) && self.can_inflect(&arguments[0])
            || word.grammar.marker == Some(Marker::EventAfter)
                && arguments.iter().all(|arg| self.can_inflect(arg))
    }

    fn tensed(&self, node: &Meaning, statement: &Meaning, marker: Marker, mode: Mode) -> Phrase {
        let past = marker == Marker::Past;
        let context = Translator {
            tense: if past { Tense::Past } else { Tense::Future },
            tense_owner: Some(node.into()),
            ..*self
        };
        if self.language.has_marker(statement, Marker::Negation)
            && let Meaning::Word { arguments, .. } = statement
            && self.can_inflect(&arguments[0])
        {
            let timing = if past {
                "at some earlier time, "
            } else {
                "at some later time, "
            };
            return self.qualify(
                phrase!(timing, context.render(statement, Mode::Statement)),
                mode,
            );
        }
        if self.can_inflect(statement) {
            if matches!(mode, Mode::Command) {
                return self.qualify(context.render(statement, Mode::Statement), mode);
            }
            return context.render(statement, mode);
        }
        let prefix = if past {
            "at some earlier time, the following was true: "
        } else {
            "at some later time, the following will be true: "
        };
        self.qualify(phrase!(prefix, self.object(statement)), mode)
    }

    fn tense_text(&self, word: &str) -> Phrase {
        let text = Phrase::from(word);
        match self.tense_owner {
            Some(owner) => text.tag(owner),
            None => text,
        }
    }

    fn relative_day_label(&self, days: i16) -> String {
        self.language
            .relative_day(days)
            .map(|(_, word)| word.english.exact.template.clone())
            .unwrap_or_else(|| {
                if days < 0 {
                    format!("{} days ago", days.unsigned_abs())
                } else {
                    format!("in {days} days")
                }
            })
    }

    fn anchored(&self, statement: &Meaning, time: &Meaning, mode: Mode) -> Phrase {
        if matches!(mode, Mode::Negative) {
            return self.qualify(self.anchored(statement, time, Mode::Statement), mode);
        }
        if matches!(time, Meaning::QuestionValue { .. })
            && matches!(mode, Mode::Question | Mode::IndirectQuestion)
        {
            let when = Phrase::from("when").tag(time);
            if self.has_direct_question_slot(statement) {
                let join = if matches!(mode, Mode::Question) {
                    ", and "
                } else {
                    " and "
                };
                return phrase!(self.render(statement, mode), join, when);
            }
            return phrase!(
                when,
                " ",
                self.render(
                    statement,
                    if matches!(mode, Mode::IndirectQuestion) {
                        Mode::Statement
                    } else {
                        mode
                    }
                )
            );
        }
        if matches!(time, Meaning::TimeDescription { .. }) {
            return phrase!(self.object(time), ", ", self.render(statement, mode));
        }
        let position = self.language.time_position(time);
        let infer_tense = match self.tense {
            Tense::Present => position != TimePosition::Open,
            Tense::FutureSubordinate => position == TimePosition::Past,
            _ => false,
        };
        let context = if infer_tense {
            Translator {
                tense: if position == TimePosition::Past {
                    Tense::Past
                } else {
                    Tense::Future
                },
                tense_owner: Some(time.into()),
                ..*self
            }
        } else {
            Translator { ..*self }
        };
        let statement = context.grouped_clause(statement, mode);
        if matches!(time, Meaning::RelativeTime { .. })
            || matches!(time, Meaning::Word { root, .. } if self.language.word(root).grammar.time_position.is_some())
        {
            return phrase!(statement, " ", self.object(time));
        }
        if let Meaning::RelativeInterval { start, end } = time
            && let (
                Meaning::RelativeTime {
                    days,
                    clock: Some(first),
                    offset_minutes,
                },
                Meaning::RelativeTime {
                    days: last,
                    clock: Some(second),
                    ..
                },
            ) = (&**start, &**end)
            && days == last
        {
            let period = Phrase::from(format!(
                "{} sometime between {} and {}{}",
                self.relative_day_label(*days),
                clock_label(first),
                clock_label(second),
                english_zone(*offset_minutes)
            ))
            .tag(time);
            return phrase!(statement, " ", period);
        }
        if self.language.has_marker(time, Marker::Now) {
            return phrase!(statement, " ", self.object(time));
        }
        let preposition = match time {
            Meaning::Temporal { interval: true, .. } | Meaning::RelativeInterval { .. } => {
                "sometime during"
            }
            Meaning::Temporal { value, .. } if value.contains('T') => "at",
            Meaning::Temporal { .. } => "on",
            _ => "at",
        };
        phrase!(statement, " ", preposition, " ", self.object(time))
    }

    fn infinitive_phrase<'a>(
        &self,
        word: &Word,
        args: &'a [Meaning],
    ) -> Option<InfinitivePhrase<'a>> {
        let control = word.infinitive_control()?;
        let (complement, participants) = args.split_last()?;
        let negative = self.language.has_marker(complement, Marker::Negation);
        let clause = if negative && let Meaning::Word { arguments, .. } = complement {
            &arguments[0]
        } else {
            complement
        };
        let Meaning::Word { root, arguments } = clause else {
            return None;
        };
        let predicate = self.language.word(root);
        if predicate.english.exact.verb.is_none() || !predicate.has_entity_subject() {
            return None;
        }
        let actor = arguments.first()?;
        if negative
            && matches!(actor, Meaning::ClassEntity { arguments, .. } if arguments.is_empty())
        {
            // “No doctor works” and “a doctor does not work” have different scopes.
            return None;
        }
        let same = self.language.infinitive_actor(word, participants) == Some(actor);
        if !same && !matches!(control, Infinitive::Independent | Infinitive::Explicit) {
            return None;
        }
        Some(InfinitivePhrase {
            clause,
            actor: (!same).then_some(actor),
            negative,
        })
    }

    fn infinitive(&self, word: &Word, args: &[Meaning]) -> Option<(&'static str, Phrase)> {
        let InfinitivePhrase {
            clause,
            actor,
            negative,
        } = self.infinitive_phrase(word, args)?;
        let complement = args.last()?;
        let prefix = if args.len() == 3 { " {1} {2}" } else { " {1}" };
        let mut phrase = Phrase::default();
        if let Some(actor) = actor {
            phrase.push(self.object(actor));
            phrase.push(" ");
        }
        let link = word.english.general.action_link.as_deref().unwrap_or("to");
        if let Some(prefix) = link.strip_suffix("to") {
            phrase.push(prefix);
        }
        if negative {
            phrase.push(Phrase::from("not").tag(complement));
            phrase.push(" ");
        }
        phrase.push("to ");
        let context = Translator {
            tense: Tense::Present,
            tense_owner: None,
            action_possessive: word
                .english
                .general
                .action_link
                .as_ref()
                .map(|_| self.subject_possessive(&args[0])),
            ..*self
        };
        phrase.push(context.render(clause, Mode::Command));
        Some((prefix, phrase.tag(clause)))
    }

    fn clause(
        &self,
        word: &Word,
        args: &[Meaning],
        mode: Mode,
        quantified: Option<Phrase>,
        phase: Option<(&str, &Meaning)>,
    ) -> Phrase {
        let context = Translator {
            subject_name: match &args[0] {
                Meaning::Name { name } => Some(name),
                _ => None,
            },
            ..*self
        };
        let frame = word.english_frame(self.natural);
        let template = frame.template.as_str();
        let action = frame.verb.as_deref().expect("validated verb");
        let past_form = frame.past.as_deref();
        let time_slot = args.len() - 1;
        let time_prefix = (word.grammar.takes.get(time_slot) == Some(&Kind::Temporal))
            .then(|| template.strip_suffix(&format!(" at {{{time_slot}}}")))
            .flatten();
        if time_prefix.is_some()
            && matches!(self.tense, Tense::Present)
            && self.language.time_position(&args[time_slot]) == TimePosition::Past
        {
            return Translator {
                tense: Tense::Past,
                tense_owner: Some((&args[time_slot]).into()),
                ..*self
            }
            .clause(word, args, mode, quantified, phase);
        }
        let negative_subject = matches!(mode, Mode::Negative)
            && matches!(&args[0], Meaning::ClassEntity { arguments, .. } if arguments.is_empty());
        let subject = if let Some(subject) = quantified {
            subject
        } else if word.is_relation()
            && matches!(args[0], Meaning::QuestionValue { .. })
            && self.query_label.is_none()
        {
            Phrase::from("who").tag(&args[0])
        } else if negative_subject
            && let Meaning::ClassEntity {
                root,
                arguments,
                modifiers,
            } = &args[0]
        {
            self.class_noun(
                self.language.word(root),
                arguments,
                modifiers,
                Some("no"),
                false,
            )
            .tag(&args[0])
        } else if let Meaning::Word { root, .. } = &args[0]
            && let result = self.language.word(root).grammar.result
            && result != Kind::Any
            && Kind::Proposition.accepts(result)
        {
            phrase!("the fact that ", self.render(&args[0], Mode::Statement))
        } else {
            self.render(&args[0], Mode::Statement)
        };
        let plural_quantity = matches!(&args[0], Meaning::Word { root, arguments }
            if (self.language.word(root).grammar.result == Kind::Measure
                    || self.language.word(root).english.general.currency_unit.is_some())
                && arguments.first().is_some_and(|number| !singular_quantity(number)));
        // “Fries are hot” still describes one serving. Only the English
        // verb changes agreement, not the number of items being described.
        let bare_plural = matches!(&args[0], Meaning::ClassEntity { root, .. }
            if self.language.word(root).english.general.bare_plural);
        let plural_subject = self.language.plural_pronoun(&args[0]).is_some()
            || matches!(args[0], Meaning::BoundEntity) && matches!(self.bound, Bound::Plural);
        let person = if self.language.has_marker(&args[0], Marker::Speaker) {
            Person::First
        } else if self.language.has_marker(&args[0], Marker::Addressee)
            || plural_subject
            || plural_quantity
            || bare_plural
        {
            Person::SecondOrPlural
        } else {
            Person::Third
        };
        let (stem, past_form) = match phase {
            Some(("break off", _)) => ("break", Some("broke")),
            Some(("stop", _)) => ("stop", Some("stopped")),
            Some((verb, _)) => (verb, None),
            None => (action, past_form),
        };
        let verb = match self.tense {
            Tense::Hypothetical if stem == "be" => "were".into(),
            Tense::Past | Tense::Hypothetical => past(stem, person, past_form),
            _ => inflect(stem, person),
        };
        let auxiliary = match self.tense {
            Tense::Past => self.tense_text("did"),
            _ if matches!(person, Person::Third) => self.operator_text("does"),
            _ => self.operator_text("do"),
        };
        let infinitive = context.infinitive(word, args);
        let body = if let Some((template, _)) = &infinitive {
            *template
        } else {
            let template = if word.omits_last(args.len()) {
                without_last_participant(word).expect("validated optional participant")
            } else {
                template
            };
            template
                .strip_prefix("{0} {verb}")
                .expect("frame translation starts with subject and verb")
        };
        let body = if self.natural
            && args
                .last()
                .is_some_and(|arg| self.language.has_marker(arg, Marker::Speaker))
        {
            body.strip_suffix(&format!(" according to {{{time_slot}}}"))
                .unwrap_or(body)
        } else {
            body
        };
        let adjusted;
        let body = if plural_subject && word.is_entity_class() && !word.is_relation() {
            adjusted = format!(
                " {}",
                word.english
                    .general
                    .plural
                    .as_deref()
                    .expect("validated class plural")
            );
            adjusted.as_str()
        } else if plural_subject
            && body.contains("{possessive}")
            && let Some(noun) = &word.english.general.plural
        {
            adjusted = format!(" {} {noun}", context.subject_possessive(&args[0]));
            adjusted.as_str()
        } else if body.contains("{possessive}") {
            adjusted = body.replace("{possessive}", context.subject_possessive(&args[0]));
            adjusted.as_str()
        } else {
            body
        };
        let question_slot = if matches!(mode, Mode::Question | Mode::IndirectQuestion) {
            args.iter().position(is_question_phrase)
        } else if let Some(object) = self.fronted_object {
            args.iter().position(|arg| Owner::from(arg) == object)
        } else {
            None
        };
        // A place can fill the whole prepositional phrase in "live here" or "go where".
        let locative = word.grammar.place_slot.and_then(|index| {
            let text = match args.get(index)? {
                Meaning::QuestionValue { .. } if question_slot.is_some() => "where",
                Meaning::Word { root, .. } => self
                    .language
                    .word(root)
                    .english
                    .general
                    .locative
                    .as_deref()?,
                _ => return None,
            };
            Some((index, text))
        });
        let shortened;
        let body = if let Some((index, _)) = locative {
            let slot = format!(" {{{index}}}");
            shortened = body
                .replace(&format!(" at{slot}"), &slot)
                .replace(&format!(" to{slot}"), &slot);
            shortened.as_str()
        } else {
            body
        };
        // An appointment can be at an instant or span a whole period.
        let timed;
        let body = if time_prefix.is_some()
            && let Some(prefix) = body.strip_suffix(&format!(" at {{{time_slot}}}"))
        {
            let index = time_slot;
            let time = &args[index];
            let prep = match time {
                Meaning::QuestionValue { .. } if question_slot == Some(index) => "",
                Meaning::RelativeTime { clock: None, .. } => "all day ",
                Meaning::RelativeTime { .. } => "",
                Meaning::RelativeInterval { .. } | Meaning::Temporal { interval: true, .. } => {
                    "throughout "
                }
                Meaning::Temporal { value, .. } if !value.contains('T') => "all day on ",
                Meaning::Word { root, .. }
                    if self.language.word(root).grammar.time_position.is_some() =>
                {
                    "throughout "
                }
                _ if self.language.has_marker(time, Marker::Now) => "",
                _ => "at ",
            };
            timed = format!("{prefix} {prep}{{{index}}}");
            &timed
        } else {
            body
        };
        let mut preverb = Phrase::default();
        let mut degree_tail = Phrase::default();
        let mut queried_degree = None;
        let adjective = body.strip_prefix(" {adverb} ");
        let mut strength = if adjective.is_some() {
            Phrase::default()
        } else {
            Phrase::from("a")
        };
        let has_strength_phrase = body.contains("{strength}") || body.contains("{degree}");
        let by_extent = word.takes_degree()
            && matches!(stem, "like" | "enjoy" | "admire" | "hate" | "pity")
            && !has_strength_phrase
            && adjective.is_none();
        let omitted_intensity = self.language.omitted_intensity(word, args.len());
        if word.takes_degree() {
            let stated_intensity = args.get(word.grammar.takes.len() - 1);
            match stated_intensity.or(omitted_intensity).expect("intensity") {
                value if self.language.has_marker(value, Marker::AnyIntensity) => {
                    if stated_intensity.is_some() {
                        let intensity = if matches!(mode, Mode::Statement | Mode::Command) {
                            "at some intensity"
                        } else {
                            "at any intensity"
                        };
                        degree_tail = phrase!(" ", Phrase::from(intensity).tag(value));
                    }
                }
                value @ Meaning::Number { .. } => {
                    degree_tail = phrase!(" (intensity ", self.render(value, Mode::Statement), ")")
                }
                value @ Meaning::QuestionValue { .. } => queried_degree = Some(value),
                value @ Meaning::Word { root, .. }
                    if self.language.word(root).grammar.result == Kind::Intensity =>
                {
                    let level = self.language.word(root);
                    let mut degree = if by_extent {
                        Phrase::from(
                            level
                                .english
                                .general
                                .extent
                                .as_deref()
                                .unwrap_or(&level.english.exact.template),
                        )
                    } else if adjective.is_some() {
                        Phrase::from(
                            level
                                .english
                                .general
                                .adverb
                                .as_deref()
                                .unwrap_or(&level.english.exact.template),
                        )
                    } else if has_strength_phrase {
                        Phrase::from(
                            level
                                .english
                                .general
                                .strength
                                .as_deref()
                                .expect("validated degree has a strength phrase"),
                        )
                    } else {
                        Phrase::from(&level.english.exact.template)
                    };
                    if stated_intensity.is_some() {
                        degree = degree.tag(value);
                    }
                    if by_extent {
                        degree_tail = phrase!(" ", degree);
                    } else if has_strength_phrase || adjective.is_some() {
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
        let complement = if word.is_relation()
            && question_slot == Some(1)
            && matches!(args[1], Meaning::QuestionValue { .. })
        {
            Phrase::default()
        } else if word.is_relation() && question_slot != Some(1) {
            phrase!(
                " ",
                context.class_noun(word, &args[1..], &[], None, plural_subject)
            )
        } else {
            expand(
                body,
                |index| {
                    if Some(index) == question_slot {
                        Phrase::default()
                    } else if let Some((place, text)) = locative
                        && index == place
                    {
                        Phrase::from(text).tag(&args[index])
                    } else if index + 1 == args.len()
                        && let Some((_, phrase)) = &infinitive
                    {
                        phrase.clone()
                    } else if let Some(quantity) = self.counted(word, args, index, question_slot) {
                        quantity
                    } else if question_slot.is_some()
                        && let Some(value @ Meaning::QuestionValue { kind: Kind::Entity }) =
                            args.get(index)
                    {
                        Phrase::from("whom or what").tag(value)
                    } else {
                        args.get(index).map_or_else(
                            || {
                                self.object(omitted_intensity.expect("intensity"))
                                    .text
                                    .into()
                            },
                            |argument| {
                                if matches!(mode, Mode::Negative)
                                    && let Meaning::ClassEntity {
                                        root,
                                        arguments,
                                        modifiers,
                                    } = argument
                                    && arguments.is_empty()
                                    && (negative_subject
                                        || self.language.word(root).english.general.bare.is_some())
                                {
                                    self.class_noun(
                                        self.language.word(root),
                                        arguments,
                                        modifiers,
                                        Some("any"),
                                        false,
                                    )
                                    .tag(argument)
                                } else if index != 0
                                    && argument == &args[0]
                                    && let Some(pronoun) = context.reflexive(argument)
                                {
                                    Phrase::from(pronoun).tag(argument)
                                } else {
                                    context.object(argument)
                                }
                            },
                        )
                    }
                },
                strength,
            )
        };
        if let Some(value) = queried_degree
            && !complement
                .marks
                .iter()
                .any(|(_, owner)| *owner == value.into())
        {
            let label = match question_slot {
                Some(index) if index + 1 != word.grammar.takes.len() => Some("what intensity"),
                Some(_) => None,
                None => self.query_label,
            };
            if let Some(label) = label {
                degree_tail = phrase!(" at ", Phrase::from(label).tag(value));
            }
        }
        // Front the adjective along with the degree in “How cold do you feel?”
        let fronted = adjective.filter(|_| question_slot == Some(1));
        let transformed = if fronted.is_some() {
            Phrase::default()
        } else {
            complement.trim_end()
        };
        let transformed = if let Some((phase, child)) = phase {
            let link = if phase == "break off" { " off " } else { " " };
            phrase!(
                link,
                Phrase::from(gerund(action, past_form)).tag(child),
                transformed
            )
        } else {
            transformed
        };
        let inflection_mode = if negative_subject
            || question_slot == Some(0)
            || matches!(mode, Mode::IndirectQuestion)
        {
            Mode::Statement
        } else {
            mode
        };
        let future_predicate = || {
            let tail = if stem == "be" {
                phrase!(" ", transformed.trim())
            } else {
                transformed.clone()
            };
            phrase!(preverb.clone(), stem, tail, degree_tail.clone())
        };
        let modal = match self.tense {
            Tense::Future => Some("will"),
            Tense::Conditional => Some("would"),
            _ => None,
        };
        let modal_text = || self.tense_text(modal.expect("validated modal"));
        let clause = match inflection_mode {
            Mode::Command => phrase!(preverb, stem, transformed, degree_tail),
            Mode::Statement if modal.is_some() => {
                phrase!(subject, " ", modal_text(), " ", future_predicate())
            }
            Mode::Question if modal.is_some() => {
                phrase!(modal_text(), " ", subject, " ", future_predicate())
            }
            Mode::Negative if modal.is_some() => phrase!(
                subject,
                " ",
                modal_text(),
                " ",
                self.operator_text("not"),
                " ",
                future_predicate()
            ),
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
                auxiliary,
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
            Mode::Statement | Mode::IndirectQuestion => {
                phrase!(subject, " ", preverb, verb, transformed, degree_tail)
            }
            Mode::Question if stem == "be" => {
                let predicate = phrase!(" ", preverb, transformed.trim()).trim_end();
                phrase!(verb, " ", subject, predicate, degree_tail)
            }
            Mode::Question => phrase!(
                auxiliary,
                " ",
                subject,
                " ",
                preverb,
                stem,
                transformed,
                degree_tail
            ),
        };
        if matches!(mode, Mode::Command) && question_slot.is_some() {
            return clause.trim_end();
        }
        if let Some(index) = question_slot.filter(|&index| index != 0) {
            if let Some((place, text)) = locative
                && index == place
            {
                return phrase!(Phrase::from(text).tag(&args[index]), " ", clause.trim_end());
            }
            if by_extent && index + 1 == word.grammar.takes.len() {
                return phrase!(Phrase::from("how much").tag(&args[index]), " ", clause);
            }
            if let Some(adjective) = fronted {
                return phrase!(
                    Phrase::from("how").tag(&args[index]),
                    " ",
                    adjective,
                    " ",
                    clause.trim_end()
                );
            }
            if word.is_relation() && matches!(args[index], Meaning::QuestionValue { .. }) {
                return phrase!(
                    context.class_noun(word, &args[1..], &[], None, plural_subject),
                    " ",
                    clause.trim_end()
                );
            }
            let question = self
                .counted(word, args, index, question_slot)
                .unwrap_or_else(|| self.render(&args[index], Mode::Statement));
            phrase!(question, " ", clause)
        } else {
            clause
        }
    }

    fn reflexive(&self, subject: &Meaning) -> Option<&str> {
        if let Some(form) = self.personal(subject) {
            Some(if form == "his" { "himself" } else { "herself" })
        } else if self.language.has_marker(subject, Marker::Speaker) {
            Some("myself")
        } else if self.language.has_marker(subject, Marker::Addressee) {
            Some("yourself")
        } else if let Some(forms) = self.language.plural_pronoun(subject) {
            Some(&forms.reflexive)
        } else if matches!(
            subject,
            Meaning::BoundEntity
                | Meaning::BoundReference {
                    kind: Kind::Entity,
                    ..
                }
                | Meaning::DiscourseReference { .. }
                | Meaning::Name { .. }
        ) {
            Some("themselves")
        } else {
            None
        }
    }

    // Only the subject's own body or belongings use this pronoun.
    // In a nested noun phrase the owner must still be rendered in full.
    fn subject_possessive(&self, subject: &Meaning) -> &str {
        match (subject, self.bound) {
            (Meaning::ClassEntity { root, .. }, _) => self
                .language
                .word(root)
                .english
                .general
                .subject_possessive
                .as_deref(),
            (Meaning::BoundEntity, Bound::Singular(_, pronoun)) => pronoun,
            (Meaning::ActionSubject, _) => self.action_possessive,
            _ => self.possessive(subject),
        }
        .unwrap_or("their")
    }

    fn possessive(&self, owner: &Meaning) -> Option<&str> {
        if let Some(form) = self.personal(owner) {
            Some(form)
        } else if self.language.has_marker(owner, Marker::Speaker) {
            Some("my")
        } else if self.language.has_marker(owner, Marker::Addressee) {
            Some("your")
        } else if let Some(forms) = self.language.plural_pronoun(owner) {
            Some(&forms.possessive)
        } else if self.natural
            && matches!(owner, Meaning::BoundEntity)
            && let Bound::Singular(_, Some(form)) = self.bound
        {
            Some(form)
        } else if matches!(owner, Meaning::BoundEntity) && matches!(self.bound, Bound::Plural) {
            Some("their")
        } else {
            None
        }
    }

    fn directive(&self, word: &Word, clause: &Meaning, mode: Mode) -> Phrase {
        let Some(subject) = self.command_subject(clause) else {
            return self.qualify(
                expand(
                    &word.english.exact.template,
                    |_| self.object(clause),
                    "a".into(),
                ),
                mode,
            );
        };
        let mut command = self.render(clause, Mode::Command);
        if word.grammar.marker == Some(Marker::Request) {
            command = phrase!("please ", command);
        }
        if self.language.plural_pronoun(subject).is_some() {
            command = phrase!(self.object(subject), ", ", command);
        }
        command
    }

    fn command_subject<'a>(&self, expression: &'a Meaning) -> Option<&'a Meaning> {
        let Meaning::Word { root, arguments } = expression else {
            return None;
        };
        let word = self.language.word(root);
        if word.grammar.marker == Some(Marker::TimeAnchor) {
            return self.command_subject(&arguments[0]);
        }
        word.english.exact.verb.as_ref()?;
        arguments.first().filter(|arg| {
            self.language.has_marker(arg, Marker::Addressee)
                || self
                    .language
                    .plural_pronoun(arg)
                    .is_some_and(|forms| forms.addressed)
        })
    }

    fn class_noun(
        &self,
        word: &Word,
        args: &[Meaning],
        modifiers: &[Meaning],
        determiner: Option<&str>,
        plural: bool,
    ) -> Phrase {
        let (article, singular) = word.class_noun(self.natural).expect("entity noun");
        let noun = if plural {
            word.english
                .general
                .plural
                .as_deref()
                .expect("class plural")
        } else {
            singular
        };
        let mut description = Phrase::default();
        for modifier in modifiers {
            description.push(self.render(modifier, Mode::Statement));
            description.push(" ");
        }
        let article = indefinite_article(&description.text, article);
        let Some(owner) = args.first() else {
            if let Some(bare) = &word.english.general.bare {
                return match determiner {
                    Some(det) => phrase!(det, " ", description, bare),
                    None => phrase!(description, bare),
                };
            }
            return phrase!(determiner.unwrap_or(article), " ", description, noun);
        };
        let noun = phrase!(description, noun);
        let possessive = if let Some(pronoun) = self.possessive(owner) {
            pronoun
        } else if matches!(owner, Meaning::QuestionValue { .. }) && self.query_label.is_none() {
            "whose"
        } else if matches!(owner, Meaning::Word { arguments, .. } if !arguments.is_empty()) {
            let prefix = if plural {
                Phrase::default()
            } else {
                phrase!(article, " ")
            };
            return phrase!(prefix, noun, " of ", self.object(owner));
        } else {
            return phrase!(self.object(owner), "'s ", noun);
        };
        phrase!(Phrase::from(possessive).tag(owner), " ", noun)
    }

    fn natural_coordination(&self, args: &[Meaning]) -> Option<Phrase> {
        let mut clauses = vec![&args[1]];
        let mut first = &args[0];
        while let Meaning::Word { root, arguments } = first
            && self.language.word(root).grammar.marker == Some(Marker::Conjunction)
        {
            clauses.push(&arguments[1]);
            first = &arguments[0];
        }
        let subject = self.language.coordinated_subject(first)?;
        let mut result = self.render(first, Mode::Statement);
        let prefix = self.render(subject, Mode::Statement).text + " ";
        let first_predicate = result.text.strip_prefix(&prefix)?;
        let mut copula = ["is ", "are ", "am ", "was ", "were "]
            .into_iter()
            .find(|verb| {
                first_predicate
                    .strip_prefix(verb)
                    .is_some_and(|tail| !tail.starts_with("not "))
            });
        if clauses.len() == 1
            && let Some(verb) = copula
            && let Meaning::Word { root, .. } = first
            && let class = self.language.word(root)
            && class.is_entity_class()
            && !class.is_relation()
            && let Meaning::Word { root, arguments } = clauses[0]
            && self.language.word(root).grammar.descriptive
            && arguments.first() == Some(subject)
            && (arguments.len() == 1 || self.language.has_marker(&arguments[1], Marker::Speaker))
            && first_predicate.strip_prefix(verb)
                == class
                    .english_frame(self.natural)
                    .template
                    .strip_prefix("{0} {verb} ")
        {
            let property = self
                .language
                .word(root)
                .english
                .general
                .modifier
                .as_deref()?;
            let (article, noun) = class.class_noun(self.natural)?;
            // Each visible part must point to a node in the original sentence.
            return Some(phrase!(
                result.slice(0..prefix.len() + verb.len()).trim_end(),
                " ",
                Phrase::from(indefinite_article(property, article)).tag(first),
                " ",
                Phrase::from(property).tag(&args[1]),
                " ",
                Phrase::from(noun).tag(first)
            ));
        }
        let mut previous = first;
        for (i, &clause) in clauses.iter().rev().enumerate() {
            let short_action = matches!(previous, Meaning::Word { root, arguments }
                if self.infinitive_phrase(self.language.word(root), arguments).is_some());
            if (self.language.embeds_clause(previous) && !short_action)
                || self.language.coordinated_subject(clause) != Some(subject)
                || self.language.has_marker(clause, Marker::Conjunction)
            {
                return None;
            }
            let predicate = self.render(clause, Mode::Statement);
            let tail = predicate.text.strip_prefix(&prefix)?;
            let joined = match (i + 1 == clauses.len(), clauses.len()) {
                (true, 1) => " and ",
                (true, _) => ", and ",
                _ => ", ",
            };
            result.push(joined);
            copula = copula.filter(|verb| {
                tail.strip_prefix(verb)
                    .is_some_and(|rest| !rest.starts_with("not "))
            });
            result.push(predicate.suffix(prefix.len() + copula.map_or(0, str::len)));
            previous = clause;
        }
        Some(result)
    }

    fn coordination(&self, word: &Word, args: &[Meaning], mode: Mode) -> Phrase {
        if self.natural
            && matches!(mode, Mode::Statement)
            && word.grammar.marker == Some(Marker::Conjunction)
            && let Some(text) = self.natural_coordination(args)
        {
            return text;
        }
        let left = self.grouped_clause(&args[0], Mode::Statement);
        let mut right = self.grouped_clause(&args[1], Mode::Statement);
        let clause_boundary = self.language.embeds_clause(&args[0])
            || matches!(&args[0], Meaning::Word { root, .. }
                if self.language.word(root).grammar.form == Form::Quantifier
                    || matches!(self.language.word(root).grammar.marker, Some(Marker::Truth | Marker::Falsity)));
        if !clause_boundary
            && word.grammar.marker == Some(Marker::Conjunction)
            && let Meaning::Word {
                root: left_root, ..
            } = &args[0]
            && self.language.word(left_root).grammar.form == Form::Frame
            && let Some(subject) = self.language.coordinated_subject(&args[0])
            && let Meaning::Word {
                root: right_root,
                arguments,
            } = &args[1]
            && self.language.word(right_root).english.exact.verb.is_some()
            && self.language.coordinated_subject(&args[1]) == Some(subject)
        {
            let subject_text = self.render(&arguments[0], Mode::Statement);
            if let Some(predicate) = right.text.strip_prefix(&subject_text.text)
                && predicate.starts_with(' ')
            {
                right = right.suffix(subject_text.text.len() + 1);
            }
        }
        let coordinator = &word.gloss;
        let separator = if clause_boundary { ", " } else { " " };
        let coordinated = phrase!(left, separator, coordinator, " ", right);
        if matches!(mode, Mode::Statement) {
            coordinated
        } else {
            self.qualify(phrase!("(", coordinated, ")"), mode)
        }
    }

    fn grouped_clause(&self, meaning: &Meaning, mode: Mode) -> Phrase {
        let text = self.render(meaning, mode);
        if matches!(mode, Mode::Statement)
            && matches!(meaning, Meaning::Word { root, .. } if self.language.word(root).grammar.form == Form::Infix)
        {
            phrase!("(", text, ")").tag(meaning)
        } else {
            text
        }
    }

    // In a chain such as "ref mujin va sidet va bibe pivno", the class
    // restricts one participant shared by every subsequent predicate.
    fn shared_restriction(&self, body: &Meaning, quantity: Phrase) -> Option<Phrase> {
        let mut clauses = Vec::new();
        let mut head = body;
        while let Meaning::Word { root, arguments } = head
            && self.language.word(root).grammar.marker == Some(Marker::Conjunction)
        {
            clauses.push((head, &arguments[1]));
            head = &arguments[0];
        }
        let Meaning::Word { root, arguments } = head else {
            return None;
        };
        let class = self.language.word(root);
        if clauses.len() < 2 || !class.is_entity_class() || arguments != &[Meaning::BoundEntity] {
            return None;
        }
        let (article, noun) = class.class_noun(self.natural)?;
        let context = Translator {
            bound: Bound::Singular(noun, class.english.general.subject_possessive.as_deref()),
            ..*self
        };
        let subject = context.bound.subject().text;
        let quantity = if self.natural {
            Phrase::from(article)
        } else {
            quantity
        };
        let mut result = phrase!(quantity, " ", Phrase::from(noun).tag(head));
        for (index, (join, clause)) in clauses.iter().rev().enumerate() {
            let predicate = if self.language.has_marker(clause, Marker::Negation)
                && let Meaning::Word { arguments, .. } = clause
            {
                &arguments[0]
            } else {
                clause
            };
            let Meaning::Word { root, arguments } = predicate else {
                return None;
            };
            if self.language.word(root).grammar.form != Form::Frame {
                return None;
            }
            if arguments.first() != Some(&Meaning::BoundEntity) {
                // A final clause may name a new actor and keep the original
                // participant as its object (“a jeweler sells that ring”).
                if self.natural
                    && index + 1 == clauses.len()
                    && arguments.contains(&Meaning::BoundEntity)
                {
                    result.push(Phrase::from(", and ").tag(*join));
                    result.push(context.render(clause, Mode::Statement));
                    return Some(result);
                }
                return None;
            }
            let rendered = context.render(clause, Mode::Statement);
            rendered.text.strip_prefix(&subject)?.strip_prefix(' ')?;
            let separator = match (index, clauses.len()) {
                (0, _) => " ",
                (_, 2) => " and ",
                (i, n) if i + 1 == n => ", and ",
                _ => ", ",
            };
            result.push(Phrase::from(separator).tag(*join));
            result.push(rendered.suffix(subject.len() + 1));
        }
        Some(result)
    }

    fn quantifier(&self, node: &Meaning, word: &Word, args: &[Meaning], mode: Mode) -> Phrase {
        let body = args.last().expect("validated quantifier");
        let universal = word.grammar.marker == Some(Marker::Universal);
        let counted = word.grammar.takes.len() == 2;
        let quantifier = if counted {
            phrase!(&word.gloss, " ", self.object(&args[0]))
        } else if universal {
            "every".into()
        } else {
            "at least one".into()
        };
        if let Meaning::Binding {
            name,
            restriction,
            body: condition,
        } = body
        {
            let label = format_name(name, " ");
            let context = Translator {
                bound: Bound::Named(&label),
                ..*self
            };
            let label = Phrase::from(label.as_str()).tag(body);
            let class = restriction.as_deref().map(|root| self.language.word(root));
            let (article, noun) = class.map_or(("an", "entity"), |word| {
                word.class_noun(self.natural).expect("validated class noun")
            });
            if word.grammar.marker == Some(Marker::Existential) && matches!(mode, Mode::Negative) {
                return phrase!(
                    "there is ",
                    self.operator_text("no"),
                    " ",
                    noun,
                    " labeled ",
                    label,
                    " such that ",
                    context.grouped_clause(condition, Mode::Statement)
                );
            }
            let introduction = if universal {
                phrase!("for every ", noun, " labeled ", label, ", ")
            } else if counted {
                let class = class.and_then(|word| word.english.general.plural.as_deref());
                if matches!(&args[0], Meaning::Number { exact } if exact == "1") {
                    phrase!("for ", quantifier, " ", noun, " labeled ", label, ", ")
                } else {
                    phrase!(
                        "for ",
                        quantifier,
                        " ",
                        class.unwrap_or("entities"),
                        " labeled ",
                        label,
                        ", "
                    )
                }
            } else {
                phrase!(
                    "there is ",
                    article,
                    " ",
                    noun,
                    " labeled ",
                    label,
                    " such that "
                )
            };
            return self.qualify(
                phrase!(
                    introduction,
                    context.grouped_clause(condition, Mode::Statement)
                ),
                mode,
            );
        }
        if word.grammar.marker == Some(Marker::Existential)
            && matches!(mode, Mode::Statement)
            && let Some(text) = self.shared_restriction(body, quantifier.clone().tag(node))
        {
            return text;
        }
        let plural = counted && !matches!(&args[0], Meaning::Number { exact } if exact == "1");
        let context = |noun, possessive| Translator {
            bound: if plural {
                Bound::Plural
            } else {
                Bound::Singular(noun, possessive)
            },
            ..*self
        };
        let text = if let Some((root, restriction, predicate)) =
            self.language.restricted_body(word.grammar.marker, body)
            && let class = self.language.word(root)
            && let Some(plural_noun) = class.english.general.plural.as_deref()
        {
            let (article, singular) = class
                .class_noun(self.natural)
                .expect("validated class noun");
            let negative_existential =
                self.natural && !universal && !counted && matches!(mode, Mode::Negative);
            let quantifier =
                if self.natural && !universal && !counted && matches!(mode, Mode::Statement) {
                    Phrase::from(article)
                } else {
                    quantifier
                };
            let context = context(
                singular,
                class.english.general.subject_possessive.as_deref(),
            );
            let noun = if plural { plural_noun } else { singular };
            let noun = Phrase::from(noun).tag(restriction);
            // A restricted subject can use the verb's ordinary agreement and
            // question order. Negation still scopes over the whole quantity.
            if (negative_existential
                || matches!(
                    mode,
                    Mode::Question | Mode::Statement | Mode::IndirectQuestion
                ))
                && let Meaning::Word { root, arguments } = predicate
                && arguments.first() == Some(&Meaning::BoundEntity)
                && let verb = self.language.word(root)
                && verb.grammar.form == Form::Frame
                && verb.english.exact.verb.is_some()
                && verb.grammar.marker.is_none()
            {
                let (quantifier, mode) = if negative_existential {
                    (Phrase::from("no"), Mode::Statement)
                } else {
                    (quantifier, mode)
                };
                let subject = phrase!(quantifier.tag(node), " ", noun);
                return context
                    .clause(verb, arguments, mode, Some(subject), None)
                    .tag(predicate);
            }
            let bound = context.bound.subject().text;
            let predicate = context.grouped_clause(predicate, Mode::Statement);
            if predicate
                .text
                .strip_prefix(&bound)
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
            phrase!(
                "for every entity, ",
                context("entity", None).grouped_clause(body, Mode::Statement)
            )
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
                context("entity", None).grouped_clause(body, Mode::Statement)
            )
        };
        self.qualify(text, mode)
    }

    fn qualify(&self, expression: Phrase, mode: Mode) -> Phrase {
        let prefix = match mode {
            Mode::Statement | Mode::IndirectQuestion => return expression,
            Mode::Question => "is it true that ",
            Mode::Negative => "it is not true that ",
            Mode::Command => "make sure that ",
        };
        phrase!(self.operator_text(prefix), expression)
    }
}

fn is_question_phrase(value: &Meaning) -> bool {
    matches!(value, Meaning::QuestionValue { .. })
        || matches!(value, Meaning::ClassEntity { arguments, .. } if matches!(arguments.as_slice(), [Meaning::QuestionValue { .. }]))
}

fn question_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Entity => "who or what",
        Kind::Possession | Kind::Food | Kind::Liquid | Kind::WrittenWork => "what",
        Kind::HealthCondition => "what condition",
        Kind::Medication => "what medicine",
        Kind::DigitalContent => "what data",
        Kind::Storage => "which storage location",
        Kind::Money => "how much money",
        Kind::FinancialAccount => "which financial account",
        Kind::Currency => "which currency",
        Kind::Temporal | Kind::Instant | Kind::Interval => "what time",
        Kind::Number | Kind::Count => "what number",
        Kind::Probability => "what probability",
        Kind::Intensity => "how strongly",
        _ => "what",
    }
}

fn expand(template: &str, mut argument: impl FnMut(usize) -> Phrase, strength: Phrase) -> Phrase {
    let mut result = Phrase::default();
    let mut remaining = template;
    while let Some((head, tail)) = remaining.split_once('{') {
        let (slot, rest) = tail.split_once('}').expect("validated template");
        result.push(head);
        let value = match slot {
            "strength" | "unit" | "adverb" => strength.clone(),
            "degree" => {
                // A mass noun takes the adjective alone ("strong anger").
                let adjective = match strength.text.as_str() {
                    "a" | "an" => "",
                    phrase => phrase
                        .strip_prefix("a ")
                        .or_else(|| phrase.strip_prefix("an "))
                        .unwrap_or(phrase),
                };
                strength.suffix(strength.text.len() - adjective.len())
            }
            _ => argument(slot.parse().expect("validated slot")),
        };
        if value.text.is_empty() && result.text.ends_with(' ') && rest.starts_with(' ') {
            result.text.pop();
        }
        result.push(value);
        remaining = rest;
    }
    result.push(remaining);
    result
}

fn singular_quantity(number: &Meaning) -> bool {
    matches!(number, Meaning::Number { exact } if exact == "1" || exact == "-1")
}

#[derive(Clone, Copy)]
enum Person {
    First,
    SecondOrPlural,
    Third,
}

fn gerund(verb: &str, past_form: Option<&str>) -> String {
    if let Some(stem) = verb.strip_suffix("ie") {
        return format!("{stem}ying");
    }
    if let Some(stem) = verb.strip_suffix('e')
        && !verb.ends_with("ee")
        && !matches!(verb, "be" | "dye")
    {
        return format!("{stem}ing");
    }
    // A doubled consonant (stopped) or added k (picnicked) carries
    // over to the participle. Irregular past forms need their own stems.
    let past = past(verb, Person::Third, past_form);
    if let Some(stem) = past.strip_suffix("ed")
        && stem.starts_with(verb)
        && stem.len() > verb.len()
    {
        return format!("{stem}ing");
    }
    if [
        "begin", "bid", "cut", "fit", "forget", "get", "hit", "put", "quit", "reset", "run", "set",
        "shed", "shut", "sit", "split", "swim", "win",
    ]
    .contains(&verb)
    {
        return format!("{verb}{}ing", verb.chars().last().unwrap());
    }
    format!("{verb}ing")
}

fn consonant_y_stem(verb: &str) -> Option<&str> {
    verb.strip_suffix('y')
        .filter(|stem| stem.ends_with(|ch: char| ch.is_ascii_alphabetic() && !"aeiou".contains(ch)))
}

fn inflect(verb: &str, person: Person) -> String {
    if verb == "be" {
        return match person {
            Person::First => "am",
            Person::SecondOrPlural => "are",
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
        _ => match consonant_y_stem(verb) {
            Some(stem) => format!("{stem}ies"),
            None => format!("{verb}s"),
        },
    }
}

fn past(verb: &str, person: Person, override_form: Option<&str>) -> String {
    if let Some(form) = override_form {
        return form.into();
    }
    let irregular = match verb {
        "be" if matches!(person, Person::SecondOrPlural) => "were",
        "be" => "was",
        "buy" => "bought",
        "deal" => "dealt",
        "drink" => "drank",
        "eat" => "ate",
        "emit" => "emitted",
        "feel" => "felt",
        "fit" => "fit",
        "give" => "gave",
        "go" => "went",
        "have" => "had",
        "hear" => "heard",
        "hold" => "held",
        "know" => "knew",
        "leave" => "left",
        "make" => "made",
        "meet" => "met",
        "occur" => "occurred",
        "pay" => "paid",
        "prefer" => "preferred",
        "refer" => "referred",
        "run" => "ran",
        "say" => "said",
        "see" => "saw",
        "send" => "sent",
        "take" => "took",
        "think" => "thought",
        "write" => "wrote",
        _ if verb.ends_with('e') => return format!("{verb}d"),
        _ => {
            return match consonant_y_stem(verb) {
                Some(stem) => format!("{stem}ied"),
                None => format!("{verb}ed"),
            };
        }
    };
    irregular.into()
}

fn indefinite_article<'a>(description: &str, fallback: &'a str) -> &'a str {
    if description.is_empty() {
        fallback
    } else if description.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

fn english_zone(offset: Option<i16>) -> String {
    offset
        .map(|offset| format!(" {}", zone_label(offset)))
        .unwrap_or_default()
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
        let zone = if value.ends_with('Z') { " UTC" } else { "" };
        format!("{time}{zone} on {date}")
    } else {
        date
    }
}
