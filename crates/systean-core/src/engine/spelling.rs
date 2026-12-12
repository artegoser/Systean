use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use chumsky::error::LabelError;
use chumsky::prelude::*;

use serde::{Deserialize, Serialize};

use super::phrase::{Owner, Phrase, phrase};
use super::{Error, Form, Kind, Language, Marker, Meaning, Syntax};

#[derive(Clone, Copy)]
struct RenderStyle {
    spoken: bool,
    compact: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Alphabet {
    pub letters: Vec<Letter>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Letter {
    pub symbol: char,
    pub pronunciation: char,
    #[serde(rename = "_type")]
    pub kind: String,
}

impl Alphabet {
    pub(super) fn read(source: &str) -> Result<Self, Error> {
        let alphabet: Self = toml::from_str(source)
            .map_err(|error| Error::new(format!("Invalid alphabet: {error}")))?;
        let mut letters = BTreeSet::new();
        let mut sounds = BTreeSet::new();
        for letter in &alphabet.letters {
            if !letter.symbol.is_ascii_lowercase()
                || !letter.pronunciation.is_lowercase()
                || !matches!(letter.kind.as_str(), "vowel" | "consonant")
                || !letters.insert(letter.symbol)
                || !sounds.insert(letter.pronunciation)
            {
                return Err(Error::new(format!(
                    "Invalid or duplicate sound for `{}`.",
                    letter.symbol
                )));
            }
        }
        if !alphabet.letters.iter().any(|letter| letter.kind == "vowel") {
            return Err(Error::new(
                "The alphabet must contain at least one vowel.".into(),
            ));
        }
        Ok(alphabet)
    }

    pub(super) fn valid_word(&self, word: &str) -> bool {
        let mut vowel = false;
        for symbol in word.chars() {
            let Some(letter) = self.letters.iter().find(|letter| letter.symbol == symbol) else {
                return false;
            };
            vowel |= letter.kind == "vowel";
        }
        vowel
    }

    pub fn pronounce(&self, text: &str) -> Result<String, Error> {
        self.transcribe(text, false)
    }

    pub fn spell(&self, phonemes: &str) -> Result<String, Error> {
        self.transcribe(phonemes, true)
    }

    fn is_multisyllabic(&self, word: &str) -> bool {
        word.chars()
            .filter(|symbol| {
                self.letters
                    .iter()
                    .any(|letter| letter.symbol == *symbol && letter.kind == "vowel")
            })
            .nth(1)
            .is_some()
    }

    pub(super) fn transcribe_phrase(&self, input: &str, reverse: bool) -> Result<String, Error> {
        let words = input
            .split_whitespace()
            .map(|word| {
                if reverse {
                    let bare = word.strip_prefix('ˈ').unwrap_or(word);
                    let spelling = self.spell(bare)?;
                    if bare != word && !self.is_multisyllabic(&spelling) {
                        return Err(Error::new(
                            "Initial stress is shown on words with more than one syllable.".into(),
                        ));
                    }
                    Ok(spelling)
                } else {
                    let speech = self.pronounce(word)?;
                    if self.is_multisyllabic(word) {
                        Ok(format!("ˈ{speech}"))
                    } else {
                        Ok(speech)
                    }
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(words.join(" "))
    }

    fn transcribe(&self, text: &str, reverse: bool) -> Result<String, Error> {
        text.chars()
            .map(|symbol| {
                if symbol.is_whitespace() || symbol == '-' {
                    return Ok(symbol);
                }
                let symbol = symbol.to_ascii_lowercase();
                self.letters
                    .iter()
                    .find_map(|letter| {
                        let (from, to) = if reverse {
                            (letter.pronunciation, letter.symbol)
                        } else {
                            (letter.symbol, letter.pronunciation)
                        };
                        (symbol == from).then_some(to)
                    })
                    .ok_or_else(|| {
                        Error::new(format!(
                            "Unsupported {} `{symbol}`.",
                            if reverse { "sound" } else { "letter" }
                        ))
                    })
            })
            .collect()
    }
}

struct CharacterCode {
    consonants: Vec<u8>,
    vowels: Vec<u8>,
}

pub(super) fn validate_quotation_code(
    alphabet: &Alphabet,
    quotation: &[String; 2],
) -> Result<(), Error> {
    let code = CharacterCode::for_alphabet(alphabet).ok_or_else(|| {
        Error::new(
            "The alphabet needs at least two consonant-vowel pairs for spelled quotations.".into(),
        )
    })?;
    if quotation.iter().any(|marker| code.decode(marker).is_some()) {
        return Err(Error::new(
            "Quotation boundaries must be distinct from character spellings.".into(),
        ));
    }
    Ok(())
}

impl CharacterCode {
    fn for_alphabet(alphabet: &Alphabet) -> Option<Self> {
        let collect = |kind| {
            alphabet
                .letters
                .iter()
                .filter(|letter| letter.kind == kind)
                .map(|letter| letter.symbol as u8)
                .collect()
        };
        let code = Self {
            consonants: collect("consonant"),
            vowels: collect("vowel"),
        };
        (code.base() >= 2).then_some(code)
    }

    fn base(&self) -> u32 {
        (self.consonants.len() * self.vowels.len()) as u32
    }

    fn encode(&self, symbol: char) -> String {
        let mut value = u32::from(symbol);
        let mut syllables = Vec::new();
        loop {
            let digit = (value % self.base()) as usize;
            syllables.push([
                self.consonants[digit / self.vowels.len()],
                self.vowels[digit % self.vowels.len()],
            ]);
            value /= self.base();
            if value == 0 {
                break;
            }
        }
        syllables
            .iter()
            .rev()
            .flatten()
            .map(|&symbol| char::from(symbol))
            .collect()
    }

    fn decode(&self, word: &str) -> Option<char> {
        let (pairs, remainder) = word.as_bytes().as_chunks::<2>();
        if pairs.is_empty() || !remainder.is_empty() {
            return None;
        }
        let value = pairs.iter().try_fold(0_u32, |value, pair| {
            let onset = self
                .consonants
                .iter()
                .position(|&letter| letter == pair[0])?;
            let vowel = self.vowels.iter().position(|&letter| letter == pair[1])?;
            let digit = (onset * self.vowels.len() + vowel) as u32;
            value.checked_mul(self.base())?.checked_add(digit)
        })?;
        char::from_u32(value)
    }
}

#[derive(Debug)]
pub(super) enum Token {
    Word(String),
    Quote(String),
    Name(String),
    End(char),
    Comma,
}

#[derive(Debug)]
pub(super) struct LocatedToken {
    pub token: Token,
    pub span: Range<usize>,
}

impl LocatedToken {
    pub(super) fn word(&self) -> Option<&str> {
        match &self.token {
            Token::Word(word) => Some(word),
            _ => None,
        }
    }
}

pub(super) fn tokenize(
    language: &Language,
    source: &str,
    spoken: bool,
) -> Result<Vec<LocatedToken>, Error> {
    let (source, offset) = if spoken {
        let trimmed = source.trim();
        match trimmed
            .strip_prefix('/')
            .and_then(|text| text.strip_suffix('/'))
        {
            Some(phonemes) => (phonemes, source.len() - source.trim_start().len() + 1),
            None => (source, 0),
        }
    } else {
        (source, 0)
    };
    let syntax = &language.syntax;
    let quotation = if spoken {
        syntax
            .quotation
            .each_ref()
            .map(|word| language.alphabet.pronounce(word).expect("validated marker"))
    } else {
        syntax.quotation.clone()
    };

    let marked = custom::<_, &str, Token, extra::Err<Rich<char>>>(|input| {
        let start = input.cursor();
        let rest = input.slice_from(&start..);
        let head = rest.split_whitespace().next().unwrap_or_default();
        if !is_marker(head, &quotation[0]) {
            return Err(<Rich<char> as LabelError<&str, &str>>::expected_found(
                ["a marked quotation"],
                input.peek().map(Into::into),
                input.span_since(&start),
            ));
        }
        let after_open = &rest[head.len()..];
        let parsed = marked_quote(&quotation, after_open).and_then(|(payload, unconsumed)| {
            let payload = if spoken {
                decode_quoted_speech(
                    language,
                    &language.alphabet.transcribe_phrase(payload, true)?,
                )?
            } else {
                payload.to_owned()
            };
            Ok((payload, unconsumed))
        });
        let suffix_len = parsed.as_ref().map_or(0, |(_, suffix)| suffix.len());
        for _ in rest[..rest.len() - suffix_len].chars() {
            input.next();
        }
        parsed
            .map(|(payload, _)| Token::Quote(payload))
            .map_err(|error| Rich::custom(input.span_since(&start), error.to_string()))
    });

    let direct = |open, close| {
        just('\\')
            .ignore_then(one_of(['\\', close]))
            .or(none_of(['\\', close]))
            .repeated()
            .collect::<String>()
            .delimited_by(just(open), just(close))
            .map(Token::Quote)
            .labelled("a complete quotation")
    };
    let punctuation = one_of(".,?!").map(|mark| {
        if mark == ',' {
            Token::Comma
        } else {
            Token::End(mark)
        }
    });
    let raw_word = any()
        .filter(|ch: &char| {
            !ch.is_whitespace() && !matches!(ch, '.' | ',' | '?' | '!' | '“' | '”' | '"')
        })
        .repeated()
        .at_least(1)
        .then(just('.').ignore_then(text::digits(10)).or_not())
        .to_slice();
    let decode_word = |word: &str| {
        if spoken {
            language.alphabet.transcribe_phrase(word, true)
        } else {
            Ok(word.to_ascii_lowercase())
        }
    };
    let name = raw_word
        .filter(|word: &&str| {
            decode_word(word)
                .ok()
                .and_then(|word| language.lookup(&word))
                .is_some_and(|(_, entry)| entry.grammar.marker == Some(Marker::Name))
        })
        .ignore_then(raw_word.padded())
        .then(
            raw_word
                .filter(|word: &&str| decode_word(word).is_ok_and(|word| word == syntax.name_part))
                .padded()
                .ignore_then(raw_word)
                .repeated()
                .collect::<Vec<_>>(),
        )
        .try_map(|(first, parts), span| {
            let mut name = Vec::new();
            for raw in std::iter::once(first).chain(parts) {
                let word =
                    decode_word(raw).map_err(|error| Rich::custom(span, error.to_string()))?;
                if !word
                    .split('-')
                    .all(|part| language.alphabet.valid_word(part))
                {
                    return Err(Rich::custom(
                        span,
                        "Use Systean letters and vowels in each name part.",
                    ));
                }
                name.push(word);
            }
            Ok(Token::Name(name.join("-")))
        });
    let word = raw_word.map(|word: &str| Token::Word(word.to_owned()));
    let written_quote = direct('"', '"')
        .or(direct('“', '”'))
        .filter(move |_| !spoken);
    let tokens = choice((marked, written_quote, name, punctuation, word))
        .map_with(|token, context| {
            let span: SimpleSpan = context.span();
            LocatedToken {
                token,
                span: span.start + offset..span.end + offset,
            }
        })
        .padded()
        .repeated()
        .collect::<Vec<_>>()
        .padded()
        .then_ignore(end())
        .parse(source)
        .into_result()
        .map_err(|errors| {
            let error = errors.first().expect("a failed parse reports an error");
            let span = error.span();
            Error::new(error.to_string()).at(span.start + offset..span.end + offset)
        })?;
    tokens
        .into_iter()
        .filter(|entry| !matches!(entry.token, Token::Comma))
        .map(|entry| {
            let LocatedToken { token, span } = entry;
            let token = if let Token::Word(raw) = token {
                let word = decode_word(&raw).map_err(|error| error.at(span.clone()))?;
                if word == syntax.utterance_end {
                    Token::End('.')
                } else if syntax.quotation.contains(&word) {
                    return Err(
                        Error::new("Quotation markers must surround a payload.".into()).at(span),
                    );
                } else if let Some(root) = language.written_aliases.get(&word) {
                    if spoken {
                        return Err(Error::new(format!(
                            "`{word}` is a written alias. Say `{root}`."
                        ))
                        .at(span));
                    }
                    Token::Word(root.clone())
                } else {
                    Token::Word(word)
                }
            } else {
                token
            };
            Ok(LocatedToken { token, span })
        })
        .collect()
}

fn is_marker(token: &str, marker: &str) -> bool {
    token
        .strip_prefix('ˈ')
        .unwrap_or(token)
        .eq_ignore_ascii_case(marker)
}

fn marked_quote<'a>(quotation: &[String; 2], source: &'a str) -> Result<(&'a str, &'a str), Error> {
    let text = source.trim_start();
    let [open, close] = quotation;
    let mut nesting = 1u32;
    let mut offset = 0;
    for part in text.split_whitespace() {
        let start = offset + text[offset..].find(part).expect("substring");
        offset = start + part.len();
        let word = part.trim_end_matches(['.', '?', '!']);
        if is_marker(word, open) {
            nesting += 1;
        } else if is_marker(word, close) {
            nesting -= 1;
            if nesting == 0 {
                return Ok((text[..start].trim_end(), &text[start + word.len()..]));
            }
        }
    }
    Err(Error::new(format!(
        "Close `{open}` quotations with `{close}`."
    )))
}

fn decode_quoted_speech(language: &Language, text: &str) -> Result<String, Error> {
    let syntax = &language.syntax;
    let mut words = text.split_whitespace();
    let first = words.next();
    if first.is_some() && first == syntax.capitalized_quote.as_deref() {
        let payload = words.collect::<Vec<_>>().join(" ");
        if !payload
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_lowercase)
        {
            return Err(Error::new(
                "A capitalized quote needs a word after its marker.".into(),
            ));
        }
        return Ok(capitalize(&payload));
    }
    if first != Some(&syntax.character_spelling) {
        return Ok(text.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    let code = CharacterCode::for_alphabet(&language.alphabet).expect("validated character code");
    words
        .map(|word| {
            code.decode(word)
                .filter(|&symbol| code.encode(symbol) == word)
                .ok_or_else(|| Error::new("Invalid character in spelled quotation.".into()))
        })
        .collect()
}

fn can_pronounce_quote(language: &Language, text: &str) -> bool {
    let syntax = &language.syntax;
    text.split(' ').all(|word| {
        word != syntax.character_spelling
            && syntax.capitalized_quote.as_deref() != Some(word)
            && !syntax.quotation.iter().any(|marker| marker == word)
            && word.bytes().all(|symbol| symbol.is_ascii_lowercase())
            && language.alphabet.valid_word(word)
    })
}

fn capitalized_quote(language: &Language, text: &str) -> Option<String> {
    language.syntax.capitalized_quote.as_ref()?;
    let first = text
        .as_bytes()
        .first()
        .filter(|first| first.is_ascii_uppercase())?;
    let lower = format!("{}{}", char::from(first.to_ascii_lowercase()), &text[1..]);
    can_pronounce_quote(language, &lower).then_some(lower)
}

fn encode_quoted_speech(language: &Language, text: &str) -> String {
    let syntax = &language.syntax;
    let payload = if can_pronounce_quote(language, text) {
        text.into()
    } else if let Some(lower) = capitalized_quote(language, text) {
        format!(
            "{} {lower}",
            syntax.capitalized_quote.as_deref().expect("enabled marker")
        )
    } else {
        let code =
            CharacterCode::for_alphabet(&language.alphabet).expect("validated character code");
        std::iter::once(syntax.character_spelling.clone())
            .chain(text.chars().map(|symbol| code.encode(symbol)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    format!("{} {payload} {}", syntax.quotation[0], syntax.quotation[1])
}

pub(super) fn quote(text: &str) -> String {
    format!("“{}”", text.replace('\\', "\\\\").replace('”', "\\”"))
}

pub(super) fn speech(
    language: &Language,
    meaning: &Meaning,
    compact: bool,
) -> (String, Option<String>) {
    let spoken = render(
        language,
        meaning,
        RenderStyle {
            spoken: true,
            compact,
        },
    );
    let transcribe = |text: &str| {
        language
            .alphabet
            .transcribe_phrase(text, false)
            .expect("surface uses the validated speech alphabet")
    };
    let pronunciation = transcribe(&spoken.text);
    let mut quotes = HashMap::new();
    collect_spelled_quotes(language, meaning, &mut quotes);
    if quotes.is_empty() {
        return (pronunciation, None);
    }
    let [open, close] = &language.syntax.quotation;
    let mut reading = Vec::new();
    let mut start = 0;
    for (range, owner) in &spoken.marks {
        if let Some(text) = quotes.get(owner) {
            let end = range.start + open.len();
            reading.push(format!("/{}/", transcribe(&spoken.text[start..end])));
            reading.push(quote(text));
            start = range.end - close.len();
        }
    }
    reading.push(format!("/{}/", transcribe(&spoken.text[start..])));
    (pronunciation, Some(reading.join(" ")))
}

fn collect_spelled_quotes<'a>(
    language: &Language,
    node: &'a Meaning,
    quotes: &mut HashMap<Owner, &'a str>,
) {
    match node {
        Meaning::Text { text }
            if !can_pronounce_quote(language, text)
                && capitalized_quote(language, text).is_none() =>
        {
            quotes.insert(node.into(), text);
        }
        Meaning::Word { arguments, .. } | Meaning::ClassEntity { arguments, .. } => {
            for argument in arguments {
                collect_spelled_quotes(language, argument, quotes);
            }
        }
        Meaning::Binding { body, .. } => collect_spelled_quotes(language, body, quotes),
        _ => {}
    }
}

fn speak_calendar(syntax: &Syntax, value: &str) -> String {
    let mut symbols = value.chars().peekable();
    let mut parts = vec![syntax.calendar[0].clone()];
    while let Some(symbol) = symbols.next() {
        if let Some(mark) = syntax.calendar_marks.get(&symbol) {
            parts.push(mark.clone());
        } else if let Some(&next) = symbols.peek().filter(|symbol| symbol.is_ascii_digit())
            && let Some(pair) = syntax.pack_digits(&format!("{symbol}{next}"))
        {
            parts.push(pair);
            symbols.next();
        } else {
            parts.push(
                syntax.digits[symbol.to_digit(10).expect("validated calendar") as usize].clone(),
            );
        }
    }
    parts.push(syntax.calendar[1].clone());
    parts.join(" ")
}

fn named_calendar(syntax: &Syntax, value: &str, spoken: bool) -> Option<String> {
    let calendar = syntax.named_calendar.as_ref()?;
    let endpoint = |value: &str, end_clock: Option<&str>| {
        let (date, time) = value
            .split_once('T')
            .map_or((value, None), |(date, time)| (date, Some(time)));
        let [year, month, day] = date.split('-').collect::<Vec<_>>().try_into().ok()?;
        let month = calendar
            .months
            .get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
        let day = day.trim_start_matches('0');
        let mut words = if spoken {
            vec![
                syntax.pack_digits(day)?,
                month.clone(),
                syntax.pack_digits(&year[..2])?,
                syntax.pack_digits(&year[2..])?,
            ]
        } else {
            vec![day.into(), month.clone(), year.into()]
        };
        if let Some(time) = time {
            words.push(calendar.clock.clone());
            words.push(clock_words(syntax, time.trim_end_matches('Z'), spoken)?);
            if let Some(end) = end_clock {
                words.push(calendar.until.clone());
                words.push(clock_words(syntax, end, spoken)?);
            }
            if time.ends_with('Z') {
                words.push(zone_words(syntax, 0, spoken)?);
            }
        }
        Some(words.join(" "))
    };
    if let Some((start, end)) = value.split_once('/') {
        if let Some((date, _)) = start.split_once('T')
            && let Some((end_date, end_time)) = end.split_once('T')
            && date == end_date
        {
            return endpoint(start, Some(end_time.trim_end_matches('Z')));
        }
        Some(format!(
            "{} {} {}",
            endpoint(start, None)?,
            calendar.until,
            endpoint(end, None)?
        ))
    } else {
        endpoint(value, None)
    }
}

pub(super) fn clock_label(clock: &str) -> &str {
    let clock = clock.strip_prefix('0').unwrap_or(clock);
    clock.strip_suffix(":00").unwrap_or(clock)
}

fn offset_label(offset: i16) -> String {
    if offset == 0 {
        return String::new();
    }
    let sign = if offset < 0 { '-' } else { '+' };
    let minutes = offset.unsigned_abs();
    let (hours, minutes) = (minutes / 60, minutes % 60);
    if minutes == 0 {
        format!("{sign}{hours}")
    } else {
        format!("{sign}{hours}:{minutes:02}")
    }
}

pub(super) fn zone_label(offset: i16) -> String {
    format!("UTC{}", offset_label(offset))
}

fn clock_words(syntax: &Syntax, clock: &str, spoken: bool) -> Option<String> {
    if !spoken {
        return Some(clock_label(clock).into());
    }
    let [hour, minute, seconds] = clock.split(':').collect::<Vec<_>>().try_into().ok()?;
    let hour = hour.strip_prefix('0').unwrap_or(hour);
    let mut words = vec![syntax.pack_digits(hour)?, syntax.pack_digits(minute)?];
    if seconds != "00" {
        words.push(syntax.pack_digits(seconds)?);
    }
    Some(words.join(" "))
}

fn zone_words(syntax: &Syntax, offset: i16, spoken: bool) -> Option<String> {
    let zone = &syntax.calendar_marks[&'Z'];
    if !spoken {
        return Some(format!("{zone}{}", offset_label(offset)));
    }
    if offset == 0 {
        return Some(zone.clone());
    }
    let direction = if offset < 0 {
        &syntax.minus
    } else {
        &syntax.plus
    };
    let amount = offset.unsigned_abs();
    Some(format!(
        "{zone} {direction} {} {}",
        syntax.pack_digits(&(amount / 60).to_string())?,
        syntax.pack_digits(&format!("{:02}", amount % 60))?
    ))
}

fn relative_date(language: &Language, days: i16, spoken: bool) -> String {
    if let Some((word, _)) = language.relative_day(days) {
        return word.to_owned();
    }
    let syntax = &language.syntax;
    let unit = &syntax
        .named_calendar
        .as_ref()
        .expect("enabled calendar")
        .day_unit;
    if spoken {
        let direction = if days < 0 {
            &syntax.minus
        } else {
            &syntax.plus
        };
        let digits = syntax
            .pack_digits(&days.unsigned_abs().to_string())
            .expect("validated digit words");
        format!("{unit} {direction} {digits}")
    } else {
        format!("{unit} {days:+}")
    }
}

fn relative_time(language: &Language, meaning: &Meaning, spoken: bool) -> String {
    let syntax = &language.syntax;
    let calendar = syntax.named_calendar.as_ref().expect("enabled calendar");
    let clock = |value| clock_words(syntax, value, spoken).expect("validated clock words");
    let zone = |offset: Option<i16>| {
        offset
            .map(|offset| {
                format!(
                    " {}",
                    zone_words(syntax, offset, spoken).expect("validated zone words")
                )
            })
            .unwrap_or_default()
    };
    match meaning {
        Meaning::RelativeInterval { start, end } => {
            if let (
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
                return format!(
                    "{} {} {} {} {}{}",
                    relative_date(language, *days, spoken),
                    calendar.clock,
                    clock(first),
                    calendar.until,
                    clock(second),
                    zone(*offset_minutes)
                );
            }
            format!(
                "{} {} {}",
                relative_time(language, start, spoken),
                calendar.until,
                relative_time(language, end, spoken)
            )
        }
        Meaning::RelativeTime {
            days,
            clock: time,
            offset_minutes,
        } => {
            let date = relative_date(language, *days, spoken);
            if let Some(time) = time {
                format!(
                    "{date} {} {}{}",
                    calendar.clock,
                    clock(time),
                    zone(*offset_minutes)
                )
            } else {
                date
            }
        }
        _ => unreachable!("relative time kind"),
    }
}

pub(super) fn written(language: &Language, meaning: &Meaning, compact: bool) -> Phrase {
    let surface = render(
        language,
        meaning,
        RenderStyle {
            spoken: false,
            compact,
        },
    );
    if let Some(terminal) = language.sentence_end(meaning) {
        phrase!(surface.capitalize(), terminal.to_string())
    } else {
        surface
    }
}

pub(super) fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|head| head.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

pub(super) fn format_name(name: &str, separator: &str) -> String {
    name.split('-')
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(separator)
}

fn name_phrase(language: &Language, meaning: &Meaning, name: &str, spoken: bool) -> Phrase {
    let name = if spoken {
        name.replace('-', &format!(" {} ", language.syntax.name_part))
    } else {
        format_name(name, "-")
    };
    phrase!(
        Phrase::from(language.marker(Marker::Name)).tag(meaning),
        " ",
        Phrase::from(name).tag(meaning)
    )
}

fn grouped(language: &Language, node: &Meaning, text: Phrase) -> Phrase {
    let [open, close] = &language.syntax.group;
    phrase!(
        Phrase::from(open).tag(node),
        " ",
        text,
        " ",
        Phrase::from(close).tag(node)
    )
}

fn argument(language: &Language, node: &Meaning, style: RenderStyle, group: bool) -> Phrase {
    let text = render(language, node, style);
    let time_boundary = style.spoken
        && !style.compact
        && matches!(
            node,
            Meaning::Temporal { .. }
                | Meaning::RelativeTime { .. }
                | Meaning::RelativeInterval { .. }
        );
    if group
        && (time_boundary
            || (!style.compact
                && matches!(node, Meaning::ClassEntity {root,arguments,..} if !arguments.is_empty() && !language.word(root).is_relation()))
            || matches!(node, Meaning::Word { arguments, .. } if !arguments.is_empty()))
    {
        grouped(language, node, text)
    } else {
        text
    }
}

fn frame(
    language: &Language,
    node: &Meaning,
    style: RenderStyle,
    negation: Option<Phrase>,
) -> Phrase {
    let Meaning::Word { root, arguments } = node else {
        unreachable!("frame node")
    };
    let mut parts = vec![argument(language, &arguments[0], style, true)];
    parts.extend(negation);
    parts.push(frame_predicate(language, node, root, arguments, style));
    Phrase::join(parts, " ")
}

fn frame_predicate(
    language: &Language,
    node: &Meaning,
    root: &str,
    arguments: &[Meaning],
    style: RenderStyle,
) -> Phrase {
    let rule = language.word(root);
    let takes = &rule.grammar.takes;
    Phrase::join(
        std::iter::once(Phrase::from(root).tag(node)).chain(
            arguments.iter().enumerate().skip(1).map(|(index, operand)| {
                let implicit_actor = || language.action_frame(operand)
                    .is_some_and(|(_, args)| matches!(args[0], Meaning::ActionSubject));
                let trailing_clause = index + 1 == takes.len()
                    && (takes[index] == Kind::Proposition || rule.grammar.action_link)
                    && (style.compact || implicit_actor())
                    && matches!(operand, Meaning::Word { root, .. } if matches!(language.word(root).grammar.form, Form::Frame | Form::Prefix | Form::Quantifier));
                if trailing_clause && let Some(actor) = language.infinitive_actor(rule, arguments) {
                    let (predicate, negative) = match operand {
                        Meaning::Word { root, arguments } if language.word(root).grammar.marker == Some(Marker::Negation) =>
                            (&arguments[0], Some(Phrase::from(root).tag(operand))),
                        _ => (operand, None),
                    };
                    if let Meaning::Word { root, arguments } = predicate
                        && language.word(root).can_share_actor()
                        && arguments.first() == Some(actor)
                    {
                        let verb = frame_predicate(language, predicate, root, arguments, style);
                        return match negative {
                            Some(negation) => phrase!(negation, " ", verb),
                            None => verb,
                        };
                    }
                }
                argument(language, operand, style, !trailing_clause)
            }),
        ),
        " ",
    )
}

fn quantifier_shorthand(
    language: &Language,
    marker: Option<Marker>,
    body: &Meaning,
    style: RenderStyle,
) -> Option<Phrase> {
    let (class, restriction, predicate) = language.restricted_body(marker, body)?;
    let Meaning::Word { root, arguments } = predicate else {
        return None;
    };
    let rule = language.word(root);
    if arguments.first() != Some(&Meaning::BoundEntity) || !rule.has_entity_subject() {
        return None;
    }
    Some(phrase!(
        Phrase::from(class).tag(restriction),
        " ",
        frame_predicate(language, predicate, root, arguments, style)
    ))
}

fn number_speech(language: &Language, exact: &str, compact: bool) -> String {
    let syntax = &language.syntax;
    if let [digit @ b'0'..=b'9'] = exact.as_bytes() {
        return syntax.digits[usize::from(digit - b'0')].clone();
    }
    let explicit = std::iter::once(syntax.number[0].as_str())
        .chain(exact.bytes().map(|symbol| match symbol {
            b'-' => syntax.minus.as_str(),
            b'.' => syntax.decimal.as_str(),
            digit => syntax.digits[usize::from(digit - b'0')].as_str(),
        }))
        .chain(std::iter::once(syntax.number[1].as_str()))
        .collect::<Vec<_>>();
    if compact && let Some(short) = number_words(syntax, exact) {
        let vowels = |form: &[&str]| {
            form.iter()
                .flat_map(|word| word.chars())
                .filter(|symbol| {
                    language
                        .alphabet
                        .letters
                        .iter()
                        .any(|letter| letter.kind == "vowel" && letter.symbol == *symbol)
                })
                .count()
        };
        let (short_vowels, explicit_vowels) = (vowels(&short), vowels(&explicit));
        if short.len() <= explicit.len()
            && short_vowels <= explicit_vowels
            && (short.len(), short_vowels) != (explicit.len(), explicit_vowels)
        {
            return short.join(" ");
        }
    }
    explicit.join(" ")
}

fn number_words<'a>(syntax: &'a Syntax, exact: &str) -> Option<Vec<&'a str>> {
    let (negative, unsigned) = exact
        .strip_prefix('-')
        .map_or((false, exact), |rest| (true, rest));
    let (integer, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, None), |(whole, part)| (whole, Some(part)));
    let mut words = Vec::new();
    if negative {
        words.push(syntax.minus.as_str());
    }
    if integer == "0" {
        words.push(syntax.digits[0].as_str());
    }
    for (group, bytes) in integer.as_bytes().rchunks(3).enumerate().rev() {
        let value: usize = std::str::from_utf8(bytes).ok()?.parse().ok()?;
        if value == 0 {
            continue;
        }
        if group > 0 {
            let magnitude = syntax
                .magnitudes
                .iter()
                .find(|(_, exponent)| **exponent as usize == group * 3)?
                .0;
            words.push(magnitude);
        }
        for (marker, digit) in [
            (&syntax.hundreds, value / 100),
            (&syntax.tens, (value / 10) % 10),
        ] {
            if digit != 0 {
                words.extend([marker.as_str(), syntax.digits[digit].as_str()]);
            }
        }
        if !value.is_multiple_of(10) {
            words.push(&syntax.digits[value % 10]);
        }
    }
    if let Some(fraction) = fraction {
        words.push(&syntax.decimal);
        words.extend(
            fraction
                .bytes()
                .map(|digit| syntax.digits[usize::from(digit - b'0')].as_str()),
        );
    }
    Some(words)
}

fn render(language: &Language, meaning: &Meaning, style: RenderStyle) -> Phrase {
    let spoken = style.spoken;
    let literal = match meaning {
        Meaning::Name { name } => return name_phrase(language, meaning, name, spoken),
        Meaning::TimeDescription { parts } => {
            return Phrase::join(parts.iter().map(|part| render(language, part, style)), " ");
        }
        Meaning::TimePart { root } | Meaning::Modifier { root } => {
            return Phrase::from(root).tag(meaning);
        }
        Meaning::ClassEntity {
            root,
            arguments,
            modifiers,
        } => {
            return Phrase::join(
                modifiers
                    .iter()
                    .map(|m| render(language, m, style))
                    .chain(std::iter::once(Phrase::from(root).tag(meaning)))
                    .chain(arguments.iter().map(|arg| {
                        if !style.compact
                            && !language.word(root).is_relation()
                            && matches!(arg, Meaning::ClassEntity { .. })
                        {
                            grouped(language, arg, render(language, arg, style))
                        } else {
                            argument(language, arg, style, true)
                        }
                    })),
                " ",
            );
        }
        Meaning::Text { text } if spoken => encode_quoted_speech(language, text),
        Meaning::Text { text } => quote(text),
        Meaning::Number { exact } if spoken => number_speech(language, exact, style.compact),
        Meaning::Number { exact } => exact.clone(),
        Meaning::Temporal { value, .. } => named_calendar(&language.syntax, value, spoken)
            .unwrap_or_else(|| {
                if spoken {
                    speak_calendar(&language.syntax, value)
                } else {
                    value.clone()
                }
            }),
        Meaning::RelativeTime { .. } | Meaning::RelativeInterval { .. } => {
            relative_time(language, meaning, spoken)
        }
        Meaning::ActionSubject => return Phrase::default(),
        Meaning::BoundEntity | Meaning::BoundValue { .. } => {
            language.marker(Marker::Reference).into()
        }
        Meaning::BoundReference { name, .. } | Meaning::DiscourseReference { name } => {
            return phrase!(
                Phrase::from(language.marker(Marker::Reference)).tag(meaning),
                " ",
                name_phrase(language, meaning, name, spoken)
            );
        }
        Meaning::Binding {
            name,
            restriction,
            body,
        } => {
            let mut parts = vec![name_phrase(language, meaning, name, spoken)];
            if let Some(class) = restriction {
                parts.push(Phrase::from(class.as_str()).tag(meaning));
            }
            parts.push(grouped(language, body, render(language, body, style)));
            return Phrase::join(parts, " ");
        }
        Meaning::QuestionValue { .. } => language.syntax.question_value.clone(),
        Meaning::Word { root, arguments } => {
            let rule = language.word(root);
            let word = Phrase::from(root).tag(meaning);
            let argument = |index: usize, needs_group: bool| {
                argument(language, &arguments[index], style, needs_group)
            };
            return match rule.grammar.form {
                Form::Value if rule.is_currency_unit() && !arguments.is_empty() => {
                    phrase!(argument(0, false), " ", word)
                }
                Form::Value => word,
                Form::Frame => frame(language, meaning, style, None),
                Form::Prefix | Form::Utterance => {
                    if rule.grammar.marker == Some(Marker::Negation)
                        && let child @ Meaning::Word {
                            root,
                            arguments: child_args,
                        } = &arguments[0]
                        && language.word(root).grammar.form == Form::Frame
                        && !matches!(&child_args[0], Meaning::Word { arguments, .. } if !arguments.is_empty())
                    {
                        return frame(language, child, style, Some(word));
                    }
                    let mut parts = vec![word];
                    parts.extend((0..arguments.len()).map(|index| argument(index, rule.grammar.form == Form::Prefix && matches!(&arguments[index], Meaning::Word { root, .. } if language.word(root).grammar.precedence > 0))));
                    Phrase::join(parts, " ")
                }
                Form::Infix | Form::UtteranceInfix => {
                    let clause_boundary = matches!(
                        rule.grammar.marker,
                        Some(Marker::Conjunction | Marker::Disjunction)
                    ) && language.embeds_clause(&arguments[0]);
                    let left_group = match &arguments[0] {
                        Meaning::Word { root, .. } => {
                            let left = language.word(root);
                            (1..rule.grammar.precedence).contains(&left.grammar.precedence)
                                && !(rule.grammar.form == Form::UtteranceInfix
                                    && rule.grammar.takes[0] == Kind::Utterance
                                    && left.grammar.result == Kind::Utterance)
                        }
                        _ => false,
                    };
                    let right_group = match &arguments[1] {
                        Meaning::Word { root, .. } => (1..=rule.grammar.precedence)
                            .contains(&language.word(root).grammar.precedence),
                        _ => false,
                    };
                    let right = if style.compact
                        && !clause_boundary
                        && rule.grammar.marker == Some(Marker::Conjunction)
                        && let Meaning::Word {
                            root,
                            arguments: right_args,
                        } = &arguments[1]
                        && language.word(root).has_entity_subject()
                        && language.coordinated_subject(&arguments[0]) == right_args.first()
                    {
                        frame_predicate(language, &arguments[1], root, right_args, style)
                    } else {
                        argument(1, right_group)
                    };
                    let left_style = RenderStyle {
                        compact: style.compact && !clause_boundary,
                        ..style
                    };
                    phrase!(
                        self::argument(language, &arguments[0], left_style, left_group),
                        " ",
                        word,
                        " ",
                        right
                    )
                }
                Form::Quantifier => {
                    let body = arguments.last().expect("binder body");
                    let mut parts = vec![word];
                    if arguments.len() == 2 {
                        parts.push(argument(0, true));
                    }
                    if style.compact
                        && let Some(short) =
                            quantifier_shorthand(language, rule.grammar.marker, body, style)
                    {
                        parts.push(short);
                    } else {
                        let rendered = render(language, body, style);
                        parts.push(if matches!(body, Meaning::Binding { .. }) {
                            rendered
                        } else {
                            grouped(language, body, rendered)
                        });
                    }
                    Phrase::join(parts, " ")
                }
            };
        }
    };
    Phrase::from(literal).tag(meaning)
}
