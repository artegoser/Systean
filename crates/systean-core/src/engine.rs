//! The Systean language shared by the terminal and browser.
mod discourse;
mod english;
mod inspection;
mod parser;
mod phrase;
mod spelling;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

pub use discourse::{Discourse, EnglishStyle, TextReference};
pub use inspection::{InspectedWord, Inspection, Syllable, TextRange};
pub use spelling::{Alphabet, Letter};

macro_rules! language_source {
    ($name:literal) => {
        ($name, include_str!(concat!("../../../language/", $name)))
    };
}

const ALPHABET: (&str, &str) = language_source!("alphabet.toml");
const LEXICON: (&str, &str) = language_source!("lexicon.toml");
const FRAME_POWER: u8 = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    message: String,
    span: Option<std::ops::Range<usize>>,
    word: Option<(usize, Option<String>)>,
    guidance: Option<Box<ErrorGuidance>>,
    related_spans: Vec<std::ops::Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ErrorGuidance {
    pub title: &'static str,
    pub help: String,
    pub examples: Vec<String>,
}

impl Error {
    fn new(message: String) -> Self {
        Self {
            message,
            span: None,
            word: None,
            guidance: None,
            related_spans: Vec::new(),
        }
    }

    fn at(mut self, span: std::ops::Range<usize>) -> Self {
        self.span = Some(span);
        self
    }

    pub fn span(&self) -> Option<std::ops::Range<usize>> {
        self.span.clone()
    }

    pub fn detail(&self) -> &str {
        &self.message
    }

    pub fn related_spans(&self) -> &[std::ops::Range<usize>] {
        &self.related_spans
    }

    pub fn guidance(&self) -> Option<&ErrorGuidance> {
        self.guidance.as_deref()
    }

    fn with_guidance(
        mut self,
        title: &'static str,
        help: impl Into<String>,
        examples: impl IntoIterator<Item = String>,
    ) -> Self {
        self.guidance = Some(Box::new(ErrorGuidance {
            title,
            help: help.into(),
            examples: examples.into_iter().collect(),
        }));
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((index, spelling)) = &self.word {
            write!(out, "Word {index}")?;
            if let Some(spelling) = spelling {
                write!(out, " (`{spelling}`)")?;
            }
            out.write_str(": ")?;
        }
        out.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Kind {
    Any,
    Entity,
    Possession,
    Food,
    Liquid,
    WrittenWork,
    HealthCondition,
    Medication,
    DigitalContent,
    Storage,
    Money,
    FinancialAccount,
    Currency,
    Text,
    Number,
    Count,
    Probability,
    Measure,
    Intensity,
    Temporal,
    Instant,
    Interval,
    Activity,
    Affect,
    SubjectiveExperience,
    SubjectiveState,
    SubjectiveEvent,
    Proposition,
    Utterance,
}

impl Kind {
    fn entity_role(self) -> Option<&'static str> {
        match self {
            Self::Possession => Some("a possession"),
            Self::Food => Some("food"),
            Self::Liquid => Some("a liquid"),
            Self::WrittenWork => Some("a written work"),
            Self::HealthCondition => Some("a health condition"),
            Self::Medication => Some("a medicine"),
            Self::DigitalContent => Some("digital content"),
            Self::Storage => Some("a digital storage location"),
            Self::Money => Some("money"),
            Self::FinancialAccount => Some("a financial account"),
            Self::Currency => Some("a currency"),
            _ => None,
        }
    }

    fn is_entity(self) -> bool {
        self == Self::Entity || self.entity_role().is_some()
    }

    fn is_proposition(self) -> bool {
        self != Self::Any && Self::Proposition.accepts(self)
    }

    fn accepts(self, actual: Self) -> bool {
        self == actual
            || self == Self::Any
            || actual == Self::Any
            || actual == Self::Entity && self.entity_role().is_some()
            || matches!(
                (self, actual),
                (Self::Temporal, Self::Interval | Self::Instant)
                    | (
                        Self::SubjectiveExperience,
                        Self::Affect | Self::SubjectiveState | Self::SubjectiveEvent
                    )
                    | (
                        Self::Proposition,
                        Self::Affect | Self::SubjectiveState | Self::SubjectiveEvent
                    )
                    | (
                        Self::Intensity | Self::Count | Self::Probability,
                        Self::Number
                    )
            )
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Form {
    Value,
    Prefix,
    #[default]
    Frame,
    Infix,
    Quantifier,
    Utterance,
    UtteranceInfix,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum Marker {
    Name,
    Reference,
    Topic,
    Focus,
    Set,
    Negation,
    Truth,
    Falsity,
    Question,
    Command,
    Request,
    Expression,
    Implication,
    Counterfactual,
    Conjunction,
    Disjunction,
    Universal,
    Existential,
    Speaker,
    Addressee,
    Now,
    TimeAnchor,
    EventAfter,
    Past,
    Future,
    AnyIntensity,
    Probability,
    Reason,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Syntax {
    group: [String; 2],
    quotation: [String; 2],
    name_part: String,
    utterance_end: String,
    question_value: String,
    number: [String; 2],
    calendar: [String; 2],
    #[serde(default)]
    named_calendar: Option<NamedCalendar>,
    character_spelling: String,
    #[serde(default)]
    capitalized_quote: Option<String>,
    minus: String,
    plus: String,
    decimal: String,
    tens: String,
    hundreds: String,
    digits: [String; 10],
    magnitudes: BTreeMap<String, u32>,
    calendar_marks: BTreeMap<char, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedCalendar {
    months: [String; 12],
    clock: String,
    until: String,
    day_unit: String,
}

impl Syntax {
    fn reserved(&self) -> impl Iterator<Item = &str> {
        [
            &self.utterance_end,
            &self.question_value,
            &self.character_spelling,
            &self.name_part,
            &self.minus,
            &self.plus,
            &self.decimal,
            &self.tens,
            &self.hundreds,
        ]
        .into_iter()
        .chain(&self.group)
        .chain(&self.quotation)
        .chain(&self.number)
        .chain(&self.calendar)
        .chain(self.named_calendar.iter().flat_map(|calendar| {
            calendar
                .months
                .iter()
                .chain([&calendar.clock, &calendar.until, &calendar.day_unit])
        }))
        .chain(&self.capitalized_quote)
        .chain(&self.digits)
        .chain(self.magnitudes.keys())
        .chain(self.calendar_marks.values())
        .map(String::as_str)
    }

    fn digit(&self, word: &str) -> Option<u8> {
        self.digits
            .iter()
            .position(|name| name == word)
            .map(|digit| digit as u8)
    }

    fn unpack_digits(&self, mut word: &str) -> Option<String> {
        let mut digits = String::new();
        while !word.is_empty() {
            let mut candidates = self
                .digits
                .iter()
                .enumerate()
                .filter_map(|(digit, name)| word.strip_prefix(name).map(|rest| (digit, rest)));
            let (digit, rest) = candidates.next()?;
            if candidates.next().is_some() {
                return None;
            }
            digits.push(char::from(b'0' + digit as u8));
            word = rest;
        }
        Some(digits)
    }

    fn pack_digits(&self, digits: &str) -> Option<String> {
        let word: String = digits
            .bytes()
            .map(|symbol| self.digits[usize::from(symbol - b'0')].as_str())
            .collect();
        (self.unpack_digits(&word).as_deref() == Some(digits)
            && !self
                .reserved()
                .any(|marker| marker == word && self.digit(marker).is_none()))
        .then_some(word)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lexicon {
    default_intensity: Option<String>,
    #[serde(default)]
    written_aliases: BTreeMap<String, String>,
    syntax: Syntax,
    words: BTreeMap<String, Word>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Dimension {
    Duration,
    Length,
    Mass,
    Temperature,
    Volume,
    ElectricCurrent,
    AmountOfSubstance,
    LuminousIntensity,
    Ratio,
    Usd,
    Eur,
}

impl fmt::Display for Dimension {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Duration => "duration",
            Self::Length => "length",
            Self::Mass => "mass",
            Self::Temperature => "temperature",
            Self::Volume => "volume",
            Self::ElectricCurrent => "electric current",
            Self::AmountOfSubstance => "amount of substance",
            Self::LuminousIntensity => "luminous intensity",
            Self::Ratio => "ratio",
            Self::Usd => "US dollar amount",
            Self::Eur => "euro amount",
        })
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Infinitive {
    Subject,
    Object,
    Independent,
    Explicit,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum TimePart {
    MonthSection,
    DayPeriod,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum TimePosition {
    Past,
    Future,
    Open,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PluralPronoun {
    object: String,
    possessive: String,
    reflexive: String,
    #[serde(default)]
    addressed: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EnglishFrame {
    template: String,
    verb: Option<String>,
    past: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct English {
    exact: EnglishFrame,
    natural: Option<EnglishFrame>,
    #[serde(default)]
    general: GeneralEnglish,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct GeneralEnglish {
    phase_verb: Option<String>,
    plural: Option<String>,
    count_noun: Option<[String; 2]>,
    currency_unit: Option<[String; 2]>,
    modifier: Option<String>,
    time_phrase: Option<String>,
    subject_possessive: Option<String>,
    strength: Option<String>,
    extent: Option<String>,
    adverb: Option<String>,
    bare: Option<String>,
    #[serde(default)]
    bare_plural: bool,
    locative: Option<String>,
    plural_pronoun: Option<PluralPronoun>,
    action_link: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub gloss: String,
    pub definition: String,
    pub grammar: Grammar,
    english: English,
}

// The dictionary exposes grammar alongside the two definitions. Translation
// templates are private to the engine.
impl Serialize for Word {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Entry<'a> {
            gloss: &'a str,
            definition: &'a str,
            #[serde(flatten)]
            grammar: &'a Grammar,
        }
        Entry {
            gloss: &self.gloss,
            definition: &self.definition,
            grammar: &self.grammar,
        }
        .serialize(serializer)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Grammar {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    descriptive: bool,
    pub result: Kind,
    #[serde(default, skip_serializing)]
    form: Form,
    #[serde(default, skip_serializing)]
    marker: Option<Marker>,
    #[serde(default, skip_serializing)]
    relative_to: Option<discourse::RelativeTarget>,
    #[serde(default)]
    pub takes: Vec<Kind>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional_last: bool,
    #[serde(default, skip_serializing)]
    class: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    roles: BTreeSet<Kind>,
    #[serde(default, skip_serializing)]
    precedence: u8,
    #[serde(default, skip_serializing)]
    pub day_offset: Option<i16>,
    #[serde(default, skip_serializing)]
    time_position: Option<TimePosition>,
    #[serde(default, skip_serializing)]
    time_part: Option<TimePart>,
    #[serde(default, skip_serializing)]
    place_slot: Option<usize>,
    #[serde(default, skip_serializing)]
    infinitive: Option<Infinitive>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    action_link: bool,
    #[serde(default, skip_serializing)]
    symbol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dimension: Option<Dimension>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    same_dimension: bool,
    #[serde(default, skip_serializing)]
    occurrence: bool,
    #[serde(default, skip_serializing)]
    unresolved: bool,
}

impl Word {
    fn is_currency_unit(&self) -> bool {
        self.grammar.form == Form::Value && self.grammar.roles.contains(&Kind::Currency)
    }

    // A currency on its own names the unit. With a preceding number it
    // denotes a sum, whose only child is that number.
    fn argument_kinds(&self, supplied: usize) -> &[Kind] {
        if self.is_currency_unit() && supplied == 1 {
            &[Kind::Number]
        } else {
            &self.grammar.takes
        }
    }

    fn omits_last(&self, supplied: usize) -> bool {
        self.grammar.optional_last && self.grammar.takes.len() == supplied + 1
    }

    fn infinitive_control(&self) -> Option<Infinitive> {
        self.grammar
            .infinitive
            .or(self.grammar.action_link.then_some(Infinitive::Subject))
    }

    fn currency_slot(&self) -> Option<usize> {
        self.english.general.count_noun.as_ref()?;
        self.grammar
            .takes
            .iter()
            .position(|&kind| kind == Kind::Currency)
    }

    pub fn takes_degree(&self) -> bool {
        self.grammar.form == Form::Frame
            && self.grammar.takes.len() > 1
            && self.grammar.takes.last() == Some(&Kind::Intensity)
    }

    fn is_entity_class(&self) -> bool {
        self.grammar.class && self.grammar.takes.first() == Some(&Kind::Entity)
    }

    fn has_entity_subject(&self) -> bool {
        self.grammar.form == Form::Frame
            && self
                .grammar
                .takes
                .first()
                .is_some_and(|kind| kind.is_entity())
            && self.grammar.result.is_proposition()
    }

    fn can_share_actor(&self) -> bool {
        !self.grammar.class && self.has_entity_subject()
    }

    fn is_relation(&self) -> bool {
        self.grammar.class && self.grammar.takes == [Kind::Entity, Kind::Entity]
    }

    fn english_frame(&self, natural: bool) -> &EnglishFrame {
        match &self.english.natural {
            Some(frame) if natural => frame,
            _ => &self.english.exact,
        }
    }

    fn class_noun(&self, natural: bool) -> Option<(&str, &str)> {
        let frame = self.english_frame(natural);
        if frame.verb.as_deref() != Some("be") {
            return None;
        }
        let body = frame.template.strip_prefix("{0} {verb} ")?;
        let body = if self.is_relation() {
            body.strip_suffix(" of {1}")?
        } else {
            body
        };
        let (article, noun) = body.split_once(' ')?;
        (matches!(article, "a" | "an") && !noun.is_empty() && !noun.contains(['{', '}']))
            .then_some((article, noun))
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Meaning {
    Word {
        root: String,
        arguments: Vec<Meaning>,
    },
    Name {
        name: String,
    },
    /// A property restricted to its enclosing noun. The speaker supplies the
    /// standard of comparison for two-place properties in this position.
    Modifier {
        root: String,
    },
    /// A noun, its ordered properties and an optional owner or relation target.
    ClassEntity {
        root: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Meaning>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        arguments: Vec<Meaning>,
    },
    Text {
        text: String,
    },
    Number {
        exact: String,
    },
    /// A time window specified by recurring calendar properties after aro.
    TimeDescription {
        parts: Vec<Meaning>,
    },
    TimePart {
        root: String,
    },
    Temporal {
        // A date-time without Z is in the speaker's local calendar.
        value: String,
        interval: bool,
    },
    RelativeTime {
        days: i16,
        clock: Option<String>,
        // None uses the speaker's local calendar, including for day boundaries.
        offset_minutes: Option<i16>,
    },
    RelativeInterval {
        start: Box<Meaning>,
        end: Box<Meaning>,
    },
    /// The actor of an action supplied by its enclosing frame. Repeating an
    /// indefinite noun or question here would introduce a second participant.
    ActionSubject,
    BoundEntity,
    BoundValue {
        kind: Kind,
    },
    BoundReference {
        name: String,
        kind: Kind,
    },
    DiscourseReference {
        name: String,
    },
    Binding {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        restriction: Option<String>,
        body: Box<Meaning>,
    },
    QuestionValue {
        kind: Kind,
    },
}

impl Meaning {
    fn word(root: impl Into<String>, arguments: Vec<Self>) -> Self {
        Self::Word {
            root: root.into(),
            arguments,
        }
    }

    fn is(&self, expected: &str) -> bool {
        matches!(self, Self::Word { root, .. } if root == expected)
    }

    fn question_values<'a>(&'a self, question: &'a str) -> impl Iterator<Item = Kind> + 'a {
        let mut stack = vec![self];
        std::iter::from_fn(move || {
            while let Some(node) = stack.pop() {
                match node {
                    Self::QuestionValue { kind } => return Some(*kind),
                    Self::Word { root, arguments }
                    | Self::ClassEntity {
                        root, arguments, ..
                    } if root != question => {
                        stack.extend(arguments.iter().rev());
                    }
                    Self::Binding { body, .. } => stack.push(body),
                    _ => {}
                }
            }
            None
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Analysis {
    pub written: String,
    pub pronunciation: String,
    /// A reading guide when exact phoneme spelling encodes a quotation character by character.
    pub reading: Option<String>,
    pub english: String,
    pub meaning: Meaning,
}

pub struct Language {
    alphabet: Alphabet,
    words: BTreeMap<String, Word>,
    default_intensity: Option<Meaning>,
    written_aliases: BTreeMap<String, String>,
    unit_symbols: BTreeMap<String, String>,
    syntax: Syntax,
    markers: BTreeMap<Marker, String>,
}

impl Language {
    pub fn standard() -> Result<Self, Error> {
        Self::from_sources(ALPHABET.1, LEXICON.1)
    }

    /// Built-in reading vocabulary, including terms specific to historical texts.
    pub fn for_reading() -> Result<Self, Error> {
        let history = language_source!("supplements/history.toml").1;
        Self::from_sources(ALPHABET.1, &format!("{}\n{history}", LEXICON.1))
    }

    pub fn from_directory(directory: impl AsRef<std::path::Path>) -> Result<Self, Error> {
        let directory = directory.as_ref();
        let read = |file| {
            let path = directory.join(file);
            std::fs::read_to_string(&path)
                .map_err(|error| Error::new(format!("{}: {error}", path.display())))
        };
        Self::from_sources(&read(ALPHABET.0)?, &read(LEXICON.0)?)
    }

    pub fn from_sources(alphabet: &str, lexicon: &str) -> Result<Self, Error> {
        let alphabet = Alphabet::read(alphabet)?;
        let Lexicon {
            default_intensity,
            written_aliases,
            syntax,
            words,
        } = toml::from_str(lexicon)
            .map_err(|error| Error::new(format!("Invalid lexicon: {error}")))?;
        let mut reserved = BTreeSet::new();
        for token in syntax.reserved() {
            if !alphabet.valid_word(token) || !reserved.insert(token) {
                return Err(Error::new(format!(
                    "Invalid or duplicate structural marker `{token}`."
                )));
            }
        }
        if syntax.calendar_marks.keys().copied().collect::<String>() != "-/:TZ"
            || syntax
                .magnitudes
                .values()
                .any(|exponent| *exponent == 0 || *exponent > 90 || exponent % 3 != 0)
        {
            return Err(Error::new("Invalid calendar or number notation.".into()));
        }
        spelling::validate_quotation_code(&alphabet, &syntax.quotation)?;
        if syntax.named_calendar.is_some()
            && (syntax
                .digits
                .iter()
                .any(|name| syntax.unpack_digits(name).is_none())
                || syntax.reserved().any(|word| {
                    syntax.digit(word).is_none() && syntax.unpack_digits(word).is_some()
                }))
        {
            return Err(Error::new(
                "The named calendar needs distinguishable digit and marker words.".into(),
            ));
        }
        let mut unit_symbols = BTreeMap::new();
        let mut markers = BTreeMap::new();
        let mut day_offsets = BTreeSet::new();
        for (root, word) in &words {
            // After a day number a month belongs to the date. In a predicate
            // slot the same name can classify a time, just like a weekday.
            let month_predicate = syntax
                .named_calendar
                .as_ref()
                .is_some_and(|calendar| calendar.months.contains(root))
                && word.grammar.form == Form::Frame
                && word.grammar.takes == [Kind::Temporal]
                && word.grammar.result == Kind::Proposition
                && word.grammar.marker.is_none();
            if !alphabet.valid_word(root) || reserved.contains(root.as_str()) && !month_predicate {
                return Err(Error::new(format!("Invalid or reserved word `{root}`.")));
            }
            let count = word.grammar.takes.len();
            let valid = match word.grammar.form {
                Form::Value => count == 0,
                Form::Prefix | Form::Utterance | Form::Frame => count > 0,
                Form::Infix | Form::UtteranceInfix => {
                    count == 2 && (1..FRAME_POWER).contains(&word.grammar.precedence)
                }
                Form::Quantifier => matches!(count, 1 | 2),
            };
            if !valid
                || word.english.exact.template.trim().is_empty()
                || word.definition.trim().is_empty()
            {
                return Err(Error::new(format!(
                    "Incomplete grammar or translation for `{root}`."
                )));
            }
            if word.grammar.result.entity_role().is_some()
                || word
                    .grammar
                    .roles
                    .iter()
                    .any(|kind| kind.entity_role().is_none() || *kind == Kind::Possession)
                || !word.grammar.roles.is_empty()
                    && !(word.is_entity_class()
                        || word.grammar.result == Kind::Entity && word.grammar.form == Form::Value)
                || word
                    .grammar
                    .takes
                    .iter()
                    .any(|kind| kind.entity_role().is_some())
                    && (!word.has_entity_subject() || word.grammar.class)
            {
                return Err(Error::new(format!("Invalid entity roles for `{root}`.")));
            }
            if word.grammar.time_position.is_some()
                && (word.grammar.form != Form::Value
                    || word.grammar.result != Kind::Interval
                    || word.grammar.marker.is_some())
            {
                return Err(Error::new(format!("Invalid relative period `{root}`.")));
            }
            if let Some(days) = word.grammar.day_offset
                && (syntax.named_calendar.is_none()
                    || word.grammar.form != Form::Value
                    || word.grammar.result != Kind::Temporal
                    || days.unsigned_abs() > 9999
                    || !day_offsets.insert(days))
            {
                return Err(Error::new(format!(
                    "Invalid or duplicate relative day `{root}`."
                )));
            }
            if word.grammar.result == Kind::Intensity
                && (word.grammar.form != Form::Value
                    || word
                        .english
                        .general
                        .strength
                        .as_deref()
                        .is_none_or(str::is_empty))
                || [
                    word.english.general.adverb.as_ref(),
                    word.english.general.extent.as_ref(),
                ]
                .into_iter()
                .flatten()
                .any(|text| word.grammar.result != Kind::Intensity || text.trim().is_empty())
                || word.grammar.occurrence
                    && (!matches!(word.grammar.form, Form::Frame | Form::Prefix)
                        || word.grammar.result != Kind::Proposition)
                || word.grammar.unresolved
                    && (!matches!(word.grammar.form, Form::Value | Form::Prefix)
                        || word.grammar.result != Kind::Any)
                || word.grammar.class
                    && (word.grammar.form != Form::Frame
                        || !(word.is_relation()
                            || matches!(word.grammar.takes.as_slice(), [kind] if !matches!(kind, Any | Utterance)))
                        || word.grammar.result != Kind::Proposition)
                || word.grammar.form == Form::Quantifier
                    && !(word.grammar.takes == [Kind::Proposition]
                        || word.grammar.takes == [Kind::Count, Kind::Proposition])
            {
                return Err(Error::new(format!(
                    "Invalid grammatical class for `{root}`."
                )));
            }
            if word.grammar.result == Kind::Measure
                && (word.grammar.form != Form::Frame
                    || word.grammar.takes != [Kind::Number]
                    || word.grammar.dimension.is_none()
                    || word
                        .english
                        .general
                        .plural
                        .as_deref()
                        .is_none_or(str::is_empty))
            {
                return Err(Error::new(format!(
                    "A measurement unit needs a number, a dimension and a plural: `{root}`."
                )));
            }
            let measures = word
                .grammar
                .takes
                .iter()
                .filter(|&&kind| kind == Kind::Measure)
                .count();
            if word.grammar.dimension.is_some()
                && word.grammar.result != Kind::Measure
                && measures == 0
                || word.grammar.same_dimension && (word.grammar.dimension.is_some() || measures < 2)
            {
                return Err(Error::new(format!(
                    "Invalid measurement constraint for `{root}`."
                )));
            }
            if word.grammar.time_part.is_some() != word.english.general.time_phrase.is_some()
                || word
                    .english
                    .general
                    .time_phrase
                    .as_ref()
                    .is_some_and(|phrase| {
                        phrase.trim().is_empty()
                            || phrase.contains(['{', '}'])
                            || month_predicate
                            || word.grammar.form != Form::Frame
                            || word.grammar.takes != [Kind::Temporal]
                            || word.grammar.result != Kind::Proposition
                    })
            {
                return Err(Error::new(format!(
                    "Invalid calendar description for `{root}`."
                )));
            }
            if word.grammar.descriptive != word.english.general.modifier.is_some()
                || word.grammar.action_link != word.english.general.action_link.is_some()
                || word.is_currency_unit() != word.english.general.currency_unit.is_some()
            {
                return Err(Error::new(format!(
                    "English forms do not match the grammar for `{root}`."
                )));
            }
            if let Some(modifier) = &word.english.general.modifier
                && (modifier.trim().is_empty()
                    || modifier.contains(['{', '}'])
                    || !word.can_share_actor()
                    || word.grammar.occurrence
                    || word.grammar.marker.is_some()
                    || !matches!(
                        word.grammar.takes.as_slice(),
                        [Kind::Entity] | [Kind::Entity, Kind::Entity]
                    ))
            {
                return Err(Error::new(format!("Invalid noun modifier for `{root}`.")));
            }
            english::validate_template(root, word)?;
            if let Some(marker) = word.grammar.marker
                && markers.insert(marker, root.clone()).is_some()
            {
                return Err(Error::new(format!(
                    "More than one root claims the {marker:?} marker."
                )));
            }
            if let Some(symbol) = &word.grammar.symbol
                && (word.grammar.result != Kind::Measure
                    || symbol.is_empty()
                    || !symbol.bytes().all(|symbol| symbol.is_ascii_lowercase())
                    || reserved.contains(symbol.as_str())
                    || words.contains_key(symbol)
                    || unit_symbols.insert(symbol.clone(), root.clone()).is_some())
            {
                return Err(Error::new(format!(
                    "Invalid or duplicate unit symbol `{symbol}`."
                )));
            }
        }
        for (alias, root) in &written_aliases {
            if !alphabet.valid_word(alias)
                || reserved.contains(alias.as_str())
                || words.contains_key(alias)
                || unit_symbols.contains_key(alias)
                || syntax.unpack_digits(alias).is_some()
                || !words
                    .get(root)
                    .is_some_and(|word| word.grammar.marker != Some(Marker::Name))
            {
                return Err(Error::new(format!(
                    "Invalid written alias `{alias}` for `{root}`."
                )));
            }
        }
        use Kind::*;
        for (marker, form, takes, result) in [
            (Marker::Speaker, Form::Value, &[][..], Entity),
            (Marker::Addressee, Form::Value, &[][..], Entity),
            (Marker::Now, Form::Value, &[][..], Instant),
            (
                Marker::TimeAnchor,
                Form::Infix,
                &[Proposition, Temporal][..],
                Proposition,
            ),
            (Marker::Name, Form::Prefix, &[Text][..], Entity),
            (Marker::Reference, Form::Value, &[][..], Any),
            (
                Marker::Negation,
                Form::Prefix,
                &[Proposition][..],
                Proposition,
            ),
            (
                Marker::Question,
                Form::Utterance,
                &[Proposition][..],
                Utterance,
            ),
            (
                Marker::Command,
                Form::Utterance,
                &[Proposition][..],
                Utterance,
            ),
            (
                Marker::Request,
                Form::Utterance,
                &[Proposition][..],
                Utterance,
            ),
            (
                Marker::Expression,
                Form::Utterance,
                &[SubjectiveExperience][..],
                Utterance,
            ),
            (
                Marker::Implication,
                Form::Infix,
                &[Proposition, Proposition][..],
                Proposition,
            ),
            (
                Marker::Conjunction,
                Form::Infix,
                &[Proposition, Proposition][..],
                Proposition,
            ),
            (
                Marker::Disjunction,
                Form::Infix,
                &[Proposition, Proposition][..],
                Proposition,
            ),
            (
                Marker::Universal,
                Form::Quantifier,
                &[Proposition][..],
                Proposition,
            ),
        ] {
            if !markers.get(&marker).is_some_and(|root| {
                let word = &words[root];
                word.grammar.form == form
                    && word.grammar.takes == takes
                    && word.grammar.result == result
            }) {
                return Err(Error::new(format!("Missing or invalid {marker:?} marker.")));
            }
        }
        for (marker, form, takes, result) in [
            (Marker::AnyIntensity, Form::Value, &[][..], Intensity),
            (Marker::Set, Form::Frame, &[Entity, Entity][..], Entity),
            (Marker::Truth, Form::Prefix, &[Proposition][..], Proposition),
            (
                Marker::Falsity,
                Form::Prefix,
                &[Proposition][..],
                Proposition,
            ),
            (
                Marker::Probability,
                Form::Infix,
                &[Proposition, Probability][..],
                Proposition,
            ),
            (
                Marker::Topic,
                Form::UtteranceInfix,
                &[Any, Proposition][..],
                Utterance,
            ),
            (
                Marker::Focus,
                Form::UtteranceInfix,
                &[Any, Proposition][..],
                Utterance,
            ),
            (
                Marker::Reason,
                Form::UtteranceInfix,
                &[Utterance, Proposition][..],
                Utterance,
            ),
        ] {
            if let Some(root) = markers.get(&marker) {
                let word = &words[root];
                if word.grammar.form != form
                    || word.grammar.takes != takes
                    || word.grammar.result != result
                {
                    return Err(Error::new(format!("Invalid grammatical marker `{root}`.")));
                }
            }
        }
        for marker in [Marker::Past, Marker::Future] {
            if let Some(root) = markers.get(&marker) {
                let word = &words[root];
                if word.grammar.form != Form::Prefix
                    || word.grammar.takes != [Proposition]
                    || word.grammar.result != Proposition
                {
                    return Err(Error::new(format!("Invalid tense marker `{root}`.")));
                }
            }
        }
        for (marker, form, takes) in [
            (Marker::Existential, Form::Quantifier, &[Proposition][..]),
            (
                Marker::EventAfter,
                Form::Infix,
                &[Proposition, Proposition][..],
            ),
        ] {
            if let Some(root) = markers.get(&marker) {
                let word = &words[root];
                if word.grammar.form != form
                    || word.grammar.takes != takes
                    || word.grammar.result != Proposition
                {
                    return Err(Error::new(format!("Invalid grammatical marker `{root}`.")));
                }
            }
        }
        if let Some(root) = markers.get(&Marker::Counterfactual) {
            let word = &words[root];
            if word.grammar.form != Form::Infix
                || word.grammar.takes != [Proposition, Proposition]
                || word.grammar.result != Proposition
            {
                return Err(Error::new(format!(
                    "Invalid counterfactual marker `{root}`."
                )));
            }
        }
        for (root, word) in &words {
            use discourse::RelativeTarget;
            let valid = match word.grammar.relative_to {
                Some(RelativeTarget::Topic | RelativeTarget::Other) => {
                    word.grammar.form == Form::Value && word.grammar.result == Entity
                }
                Some(RelativeTarget::Statement) => {
                    word.grammar.result == Utterance
                        && (word.grammar.form == Form::Value
                            || word.grammar.form == Form::Utterance
                                && word.grammar.takes == [Proposition])
                }
                Some(RelativeTarget::Retraction | RelativeTarget::PolarQuestion) => {
                    word.grammar.result == Utterance && word.grammar.form == Form::Value
                }
                Some(RelativeTarget::Replacement) => {
                    word.grammar.result == Utterance
                        && word.grammar.form == Form::Utterance
                        && word.grammar.takes == [Proposition]
                }
                None => true,
            };
            if !valid {
                return Err(Error::new(format!("Invalid relative reference `{root}`.")));
            }
        }
        let default_intensity = default_intensity
            .map(|root| {
                if words
                    .get(&root)
                    .is_some_and(|word| word.grammar.result == Intensity)
                {
                    Ok(Meaning::word(root, vec![]))
                } else {
                    Err(Error::new(format!("Invalid default intensity `{root}`.")))
                }
            })
            .transpose()?;
        Ok(Self {
            alphabet,
            words,
            default_intensity,
            written_aliases,
            unit_symbols,
            syntax,
            markers,
        })
    }

    pub fn alphabet(&self) -> &Alphabet {
        &self.alphabet
    }

    pub fn words(&self) -> &BTreeMap<String, Word> {
        &self.words
    }

    pub fn analyze(&self, source: &str) -> Result<Analysis, Error> {
        Ok(self
            .project(
                &spelling::tokenize(self, source, false)?,
                false,
                false,
                None,
            )?
            .analysis)
    }

    pub fn analyze_spoken(&self, source: &str) -> Result<Analysis, Error> {
        Ok(self
            .project(&spelling::tokenize(self, source, true)?, true, false, None)?
            .analysis)
    }

    pub fn inspect(&self, source: &str, spoken: bool) -> Result<Inspection, Error> {
        self.project(
            &spelling::tokenize(self, source, spoken)?,
            spoken,
            true,
            None,
        )
    }

    pub fn discourse(&self) -> Discourse<'_> {
        Discourse::new(self)
    }

    pub fn inspect_text(&self, source: &str, spoken: bool) -> Result<Vec<Inspection>, Error> {
        self.inspect_text_with_style(source, spoken, EnglishStyle::Exact)
    }

    /// Align each sentence with its English rendering in the selected style.
    pub fn inspect_text_with_style(
        &self,
        source: &str,
        spoken: bool,
        style: EnglishStyle,
    ) -> Result<Vec<Inspection>, Error> {
        let tokens = spelling::tokenize(self, source, spoken)?;
        let mut sentences =
            tokens.split_inclusive(|token| matches!(token.token, spelling::Token::End(_)));
        let first = sentences.next().unwrap_or(&[]);
        let mut discourse = self.discourse().with_english_style(style);
        let (mut previous_byte, mut previous_utf16) = (0, 0);
        std::iter::once(first)
            .chain(sentences)
            .map(|sentence| {
                let mut result = self.project(sentence, spoken, true, Some(&mut discourse))?;
                let first_byte = sentence.first().expect("parsed sentence").span.start;
                let last_byte = sentence.last().expect("parsed sentence").span.end;
                let start =
                    previous_utf16 + source[previous_byte..first_byte].encode_utf16().count();
                let end = start + source[first_byte..last_byte].encode_utf16().count();
                (previous_byte, previous_utf16) = (last_byte, end);
                result.source_range = Some(TextRange { start, end });
                Ok(result)
            })
            .collect()
    }

    fn project<'a>(
        &'a self,
        tokens: &[spelling::LocatedToken],
        spoken: bool,
        inspect: bool,
        discourse: Option<&mut Discourse<'a>>,
    ) -> Result<Inspection, Error> {
        let mut parsed = parser::parse(self, tokens, spoken)?;
        let written = self.validated_surface(
            &parsed.meaning,
            false,
            |compact| spelling::written(self, &parsed.meaning, compact),
            |surface| &surface.text,
        )?;
        let (pronunciation, reading) = self.validated_surface(
            &parsed.meaning,
            true,
            |compact| spelling::speech(self, &parsed.meaning, compact),
            |surface| &surface.0,
        )?;
        let mut standalone = self.discourse();
        let discourse = discourse.unwrap_or(&mut standalone);
        let references = discourse.resolve(&parsed, &written).map_err(|error| {
            error.at(tokens.first().unwrap().span.start..tokens.last().unwrap().span.end)
        })?;
        let english = english::translate(self, &parsed.meaning, &references, discourse);
        let words = if inspect {
            inspection::words(self, &parsed.meaning, &written, &english, &references)
        } else {
            Vec::new()
        };
        // Fill implicit slots after rendering so only spoken or written words are inspected.
        self.fill_default_intensities(&mut parsed.meaning);
        Ok(Inspection {
            analysis: Analysis {
                written: written.text,
                pronunciation,
                reading,
                english: english.text,
                meaning: parsed.meaning,
            },
            words,
            source_range: None,
        })
    }

    fn validated_surface<T>(
        &self,
        meaning: &Meaning,
        spoken: bool,
        render: impl Fn(bool) -> T,
        text: impl Fn(&T) -> &str,
    ) -> Result<T, Error> {
        let validate = |surface: &T| {
            let tokens = spelling::tokenize(self, text(surface), spoken)?;
            let recovered = parser::parse(self, &tokens, spoken)?;
            if &recovered.meaning == meaning {
                Ok(())
            } else {
                Err(Error::new(
                    "This expression changes meaning between written and spoken forms.".into(),
                ))
            }
        };
        let compact = render(true);
        if validate(&compact).is_ok() {
            return Ok(compact);
        }
        let explicit = render(false);
        validate(&explicit).map_err(|error| {
            let form = if spoken { "spoken" } else { "written" };
            // The verification error locates the generated text, which has different offsets.
            Error::new(format!(
                "The canonical {form} form could not preserve this expression. {}",
                error.detail()
            ))
        })?;
        Ok(explicit)
    }

    fn omitted_intensity(&self, word: &Word, supplied: usize) -> Option<&Meaning> {
        self.default_intensity
            .as_ref()
            .filter(|_| word.takes_degree() && word.grammar.takes.len() == supplied + 1)
    }

    fn fill_default_intensities(&self, meaning: &mut Meaning) {
        if let Meaning::Binding { body, .. } = meaning {
            self.fill_default_intensities(body);
        }
        if let Meaning::Word { root, arguments }
        | Meaning::ClassEntity {
            root, arguments, ..
        } = meaning
        {
            for argument in arguments.iter_mut() {
                self.fill_default_intensities(argument);
            }
            if let Some(value) = self.omitted_intensity(self.word(root), arguments.len()) {
                arguments.push(value.clone());
            }
        }
    }

    fn check_conflicting_claims(
        &self,
        parsed: &parser::Parsed,
        references: &HashMap<phrase::Owner, discourse::ResolvedReference>,
    ) -> Result<(), Error> {
        let Some(mut assertion) = self.asserted_content(&parsed.meaning) else {
            return Ok(());
        };
        while let Meaning::Word { root, arguments } = assertion {
            if !matches!(
                self.word(root).grammar.marker,
                Some(Marker::TimeAnchor | Marker::Past | Marker::Future | Marker::Truth)
            ) {
                break;
            }
            assertion = &arguments[0];
        }
        if !self.has_marker(assertion, Marker::Conjunction) {
            return Ok(());
        }

        let mut pending = vec![(assertion, None)];
        let mut claims = HashMap::new();
        let mut probabilities = HashMap::new();
        while let Some((clause, location)) = pending.pop() {
            let (fact, mut positive) = self.claim_polarity(clause);
            if positive
                && let Meaning::Word { root, arguments } = fact
                && self.word(root).grammar.marker == Some(Marker::Conjunction)
            {
                let ranges = parsed.conjunctions.get(&arguments.as_ptr());
                pending.extend(
                    arguments
                        .iter()
                        .enumerate()
                        .rev()
                        .map(|(index, argument)| (argument, ranges.map(|ranges| &ranges[index]))),
                );
                continue;
            }
            if self.has_unresolved_value(fact) {
                continue;
            }
            let mut key = if let Meaning::Word { root, arguments } = fact
                && self.word(root).grammar.marker == Some(Marker::TimeAnchor)
                && self.is_instant(&arguments[1])
            {
                let (anchored, anchored_positive) = self.claim_polarity(&arguments[0]);
                positive = positive == anchored_positive;
                Meaning::word(
                    root,
                    vec![
                        self.claim_key(anchored, &mut Vec::new(), references),
                        self.claim_key(&arguments[1], &mut Vec::new(), references),
                    ],
                )
            } else {
                self.claim_key(fact, &mut Vec::new(), references)
            };
            self.fill_default_intensities(&mut key);
            if positive
                && let Meaning::Word { root, arguments } = &key
                && self.word(root).grammar.marker == Some(Marker::Probability)
                && let [proposition, Meaning::Number { exact }] = arguments.as_slice()
                && let Some((previous, earlier)) =
                    probabilities.insert(proposition.clone(), (exact.clone(), location))
                && previous != *exact
            {
                let mut error = Error::new(
                    "This sentence gives different probabilities to the same claim.".into(),
                )
                .with_guidance(
                    "Conflicting probabilities",
                    "Use one probability for this claim in the current model.",
                    [],
                );
                error.related_spans = [earlier, location].into_iter().flatten().cloned().collect();
                return Err(error);
            }
            // A specific degree entails the presence of the feeling. A denial of
            // that degree leaves other strengths possible.
            let general = positive
                .then(|| self.without_specific_degree(&key))
                .flatten();
            for key in std::iter::once(key).chain(general) {
                if let Some(&(sign, earlier)) = claims.get(&key)
                    && sign != positive
                {
                    let mut error =
                        Error::new("This sentence asserts a claim and its negation.".into())
                            .with_guidance(
                                "Conflicting claims",
                                "One clause asserts what the other denies. Revise one of them.",
                                [],
                            );
                    error.related_spans =
                        [earlier, location].into_iter().flatten().cloned().collect();
                    return Err(error);
                }
                claims.insert(key, (positive, location));
            }
        }
        Ok(())
    }

    fn without_specific_degree(&self, key: &Meaning) -> Option<Meaning> {
        let Meaning::Word { root, arguments } = key else {
            return None;
        };
        let word = self.word(root);
        if word.grammar.marker == Some(Marker::TimeAnchor) {
            let claim = self.without_specific_degree(&arguments[0])?;
            return Some(Meaning::word(root, vec![claim, arguments[1].clone()]));
        }
        let (degree, rest) = arguments.split_last()?;
        if !word.takes_degree() || self.has_marker(degree, Marker::AnyIntensity) {
            return None;
        }
        let any = self.markers.get(&Marker::AnyIntensity)?;
        let mut args = rest.to_vec();
        args.push(Meaning::word(any, vec![]));
        Some(Meaning::word(root, args))
    }

    fn claim_polarity<'m>(&self, mut claim: &'m Meaning) -> (&'m Meaning, bool) {
        let mut positive = true;
        while let Meaning::Word { root, arguments } = claim {
            match self.word(root).grammar.marker {
                Some(Marker::Truth) => {}
                Some(Marker::Negation | Marker::Falsity) => positive = !positive,
                _ => break,
            }
            claim = &arguments[0];
        }
        (claim, positive)
    }

    fn time_position(&self, time: &Meaning) -> TimePosition {
        match time {
            Meaning::RelativeTime { days, .. } if *days < 0 => TimePosition::Past,
            Meaning::RelativeTime { days, .. } if *days > 0 => TimePosition::Future,
            Meaning::RelativeInterval { start, end } => {
                let position = self.time_position(start);
                if position == self.time_position(end) {
                    position
                } else {
                    TimePosition::Open
                }
            }
            Meaning::Word { root, .. } => self
                .word(root)
                .grammar
                .time_position
                .unwrap_or(TimePosition::Open),
            _ => TimePosition::Open,
        }
    }

    fn is_instant(&self, time: &Meaning) -> bool {
        match time {
            Meaning::Temporal { value, interval } => !interval && value.ends_with('Z'),
            Meaning::RelativeTime {
                clock,
                offset_minutes,
                ..
            } => clock.is_some() && offset_minutes.is_some(),
            Meaning::BoundValue { kind } | Meaning::BoundReference { kind, .. } => {
                *kind == Kind::Instant
            }
            Meaning::Word { root, .. } => self.word(root).grammar.result == Kind::Instant,
            _ => false,
        }
    }

    fn has_unresolved_value(&self, node: &Meaning) -> bool {
        match node {
            Meaning::Word { root, arguments }
            | Meaning::ClassEntity {
                root, arguments, ..
            } => {
                self.word(root).grammar.unresolved
                    || arguments
                        .iter()
                        .any(|child| self.has_unresolved_value(child))
            }
            Meaning::Binding { body, .. } => self.has_unresolved_value(body),
            _ => false,
        }
    }

    // Compare lexical references by depth and discourse references by resolved identity.
    fn claim_key<'m>(
        &self,
        claim: &'m Meaning,
        labels: &mut Vec<Option<&'m str>>,
        references: &HashMap<phrase::Owner, discourse::ResolvedReference>,
    ) -> Meaning {
        if let Some(entity) = references
            .get(&claim.into())
            .and_then(discourse::ResolvedReference::entity_term)
        {
            return entity;
        }
        match claim {
            Meaning::ClassEntity {
                root,
                arguments,
                modifiers,
            } => Meaning::ClassEntity {
                modifiers: modifiers.clone(),
                root: root.clone(),
                arguments: arguments
                    .iter()
                    .map(|arg| self.claim_key(arg, labels, references))
                    .collect(),
            },
            Meaning::Word { root, arguments } => {
                let quantifier = self.word(root).grammar.form == Form::Quantifier;
                let (arguments, anonymous_body) = match arguments.split_last() {
                    Some((body, arguments))
                        if quantifier && !matches!(body, Meaning::Binding { .. }) =>
                    {
                        (arguments, Some(body))
                    }
                    _ => (arguments.as_slice(), None),
                };
                let mut arguments = arguments
                    .iter()
                    .map(|child| self.claim_key(child, labels, references))
                    .collect::<Vec<_>>();
                if let Some(body) = anonymous_body {
                    labels.push(None);
                    arguments.push(self.claim_key(body, labels, references));
                    labels.pop();
                } else if quantifier && let Some(body) = arguments.pop() {
                    let body = match body {
                        Meaning::Binding {
                            restriction: Some(class),
                            body,
                            ..
                        } if self.word(&class).grammar.takes == [Kind::Entity] => {
                            let combiner =
                                if self.word(root).grammar.marker == Some(Marker::Universal) {
                                    Marker::Implication
                                } else {
                                    Marker::Conjunction
                                };
                            let subject = Meaning::BoundReference {
                                name: "0".into(),
                                kind: Kind::Entity,
                            };
                            Meaning::word(
                                self.marker(combiner),
                                vec![Meaning::word(class, vec![subject]), *body],
                            )
                        }
                        other => other,
                    };
                    arguments.push(body);
                }
                if self.word(root).grammar.marker == Some(Marker::Set) {
                    arguments.sort_unstable();
                    arguments.dedup();
                }
                Meaning::word(root, arguments)
            }
            Meaning::Binding {
                name,
                restriction,
                body,
            } => {
                labels.push(Some(name));
                let body = self.claim_key(body, labels, references);
                labels.pop();
                if restriction.is_some() {
                    Meaning::Binding {
                        name: String::new(),
                        restriction: restriction.clone(),
                        body: Box::new(body),
                    }
                } else {
                    body
                }
            }
            Meaning::BoundReference { name, kind } => {
                let depth = labels
                    .iter()
                    .rev()
                    .position(|label| *label == Some(name.as_str()))
                    .expect("a bound reference has a lexical binder");
                Meaning::BoundReference {
                    name: depth.to_string(),
                    kind: *kind,
                }
            }
            Meaning::BoundEntity => Meaning::BoundReference {
                name: "0".into(),
                kind: Kind::Entity,
            },
            Meaning::BoundValue { kind } => Meaning::BoundReference {
                name: "0".into(),
                kind: *kind,
            },
            other => other.clone(),
        }
    }

    fn lookup<'a>(&'a self, spelling: &str) -> Option<(&'a str, &'a Word)> {
        let spelling = self
            .unit_symbols
            .get(spelling)
            .map_or(spelling, String::as_str);
        self.words
            .get_key_value(spelling)
            .map(|(root, word)| (root.as_str(), word))
    }

    fn restricted_body<'a>(
        &self,
        marker: Option<Marker>,
        body: &'a Meaning,
    ) -> Option<(&'a str, &'a Meaning, &'a Meaning)> {
        let combiner = if marker == Some(Marker::Universal) {
            Marker::Implication
        } else {
            Marker::Conjunction
        };
        let Meaning::Word { root, arguments } = body else {
            return None;
        };
        let [restriction, predicate] = arguments.as_slice() else {
            return None;
        };
        let Meaning::Word {
            root: class,
            arguments,
        } = restriction
        else {
            return None;
        };
        let rule = self.word(class);
        (root == self.marker(combiner)
            && arguments == &[Meaning::BoundEntity]
            && rule.grammar.form == Form::Frame
            && rule.grammar.takes == [Kind::Entity]
            && rule.grammar.result == Kind::Proposition)
            .then_some((class.as_str(), restriction, predicate))
    }

    fn check_entity_role(&self, expected: Kind, root: &str) -> Result<(), Error> {
        let word = self.word(root);
        // Possession is open to ordinary nouns. A condition describes its bearer
        // and cannot be held or owned as an item.
        let compatible = match expected {
            Kind::Possession => !word.grammar.roles.contains(&Kind::HealthCondition),
            _ => word.grammar.roles.contains(&expected),
        };
        if let Some(role) = expected.entity_role()
            && !compatible
            && !word.grammar.unresolved
            && word.grammar.relative_to.is_none()
        {
            return Err(Error::new(format!(
                "Expected {role} here. `{root}` means {}.",
                word.gloss
            )));
        }
        Ok(())
    }

    fn word(&self, root: &str) -> &Word {
        &self.words[root]
    }

    fn marker(&self, marker: Marker) -> &str {
        &self.markers[&marker]
    }

    fn relative_day(&self, days: i16) -> Option<(&str, &Word)> {
        self.words
            .iter()
            .find(|(_, word)| word.grammar.day_offset == Some(days))
            .map(|(root, word)| (root.as_str(), word))
    }

    fn sentence_end(&self, meaning: &Meaning) -> Option<char> {
        let Meaning::Word { root, .. } = self.utterance_head(meaning) else {
            return None;
        };
        let word = self.word(root);
        match word.grammar.marker {
            Some(Marker::Question) => Some('?'),
            Some(Marker::Command) => Some('!'),
            _ if word.grammar.result == Kind::Utterance
                || Kind::Proposition.accepts(word.grammar.result)
                    && word.grammar.result != Kind::Any =>
            {
                Some('.')
            }
            _ => None,
        }
    }

    fn utterance_head<'a>(&self, mut meaning: &'a Meaning) -> &'a Meaning {
        while let Meaning::Word { root, arguments } = meaning {
            let word = self.word(root);
            if word.grammar.form != Form::UtteranceInfix || word.grammar.takes[0] != Kind::Utterance
            {
                break;
            }
            meaning = &arguments[0];
        }
        meaning
    }

    fn is_statement(&self, node: &Meaning) -> bool {
        self.asserted_content(node).is_some()
    }

    fn asserted_content<'a>(&self, meaning: &'a Meaning) -> Option<&'a Meaning> {
        let mut node = self.utterance_head(meaning);
        while let Meaning::Word { root, arguments } = node {
            let word = self.word(root);
            node = match word.grammar.form {
                Form::UtteranceInfix if word.grammar.takes[1].is_proposition() => &arguments[1],
                Form::Utterance
                    if word
                        .grammar
                        .relative_to
                        .is_some_and(discourse::RelativeTarget::refers_to_statement) =>
                {
                    &arguments[0]
                }
                _ if word.grammar.marker == Some(Marker::Truth) => &arguments[0],
                _ => return word.grammar.result.is_proposition().then_some(node),
            };
        }
        None
    }

    fn embeds_clause(&self, mut meaning: &Meaning) -> bool {
        while let Meaning::Word { root, arguments } = meaning {
            let word = self.word(root);
            if matches!(
                word.grammar.marker,
                Some(Marker::Negation | Marker::Past | Marker::Future)
            ) {
                meaning = &arguments[0];
            } else {
                return word.grammar.form == Form::Frame
                    && word
                        .grammar
                        .takes
                        .iter()
                        .any(|kind| matches!(kind, Kind::Proposition | Kind::Utterance));
            }
        }
        false
    }

    fn has_marker(&self, meaning: &Meaning, marker: Marker) -> bool {
        self.markers
            .get(&marker)
            .is_some_and(|root| meaning.is(root))
    }

    fn plural_pronoun(&self, meaning: &Meaning) -> Option<&PluralPronoun> {
        let Meaning::Word { root, .. } = meaning else {
            return None;
        };
        self.word(root).english.general.plural_pronoun.as_ref()
    }

    fn coordinated_subject<'a>(&self, meaning: &'a Meaning) -> Option<&'a Meaning> {
        let Meaning::Word { root, arguments } = meaning else {
            return None;
        };
        let word = self.word(root);
        match word.grammar.marker {
            Some(Marker::Conjunction) => return self.coordinated_subject(&arguments[1]),
            Some(
                Marker::Negation
                | Marker::Truth
                | Marker::Falsity
                | Marker::TimeAnchor
                | Marker::Past
                | Marker::Future,
            ) => {
                return self.coordinated_subject(&arguments[0]);
            }
            _ => {}
        }
        if !word.has_entity_subject() {
            return None;
        }
        self.shareable_subject(&arguments[0])
    }

    fn infinitive_actor<'a>(&self, word: &Word, arguments: &'a [Meaning]) -> Option<&'a Meaning> {
        let index = match word.infinitive_control()? {
            Infinitive::Object => 1,
            Infinitive::Subject | Infinitive::Independent => 0,
            Infinitive::Explicit => return None,
        };
        let subject = arguments.get(index)?;
        if word.grammar.action_link
            && matches!(
                subject,
                Meaning::ClassEntity { .. } | Meaning::QuestionValue { .. }
            )
        {
            return Some(&Meaning::ActionSubject);
        }
        self.shareable_subject(subject)
    }

    fn action_frame<'a>(&self, mut action: &'a Meaning) -> Option<(&Word, &'a [Meaning])> {
        if let Meaning::Word { root, arguments } = action
            && self.word(root).grammar.marker == Some(Marker::Negation)
        {
            action = &arguments[0];
        }
        let Meaning::Word { root, arguments } = action else {
            return None;
        };
        let word = self.word(root);
        word.can_share_actor().then_some((word, arguments))
    }

    fn shareable_subject<'a>(&self, subject: &'a Meaning) -> Option<&'a Meaning> {
        match subject {
            Meaning::Name { .. }
            | Meaning::ActionSubject
            | Meaning::BoundEntity
            | Meaning::DiscourseReference { .. }
            | Meaning::BoundReference {
                kind: Kind::Entity, ..
            } => Some(subject),
            Meaning::Word { root, arguments }
                if arguments.is_empty() && self.word(root).grammar.result == Kind::Entity =>
            {
                Some(subject)
            }
            _ => None,
        }
    }
}
