use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use chumsky::error::LabelError;
use chumsky::prelude::*;

use serde::{Deserialize, Serialize};

use super::phrase::{Owner, Phrase, phrase};
use super::{Error, Form, Language, Marker, Meaning, Syntax};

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
                decode_quoted_speech(syntax, &language.alphabet.transcribe_phrase(payload, true)?)?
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
                .is_some_and(|(_, entry)| entry.marker == Some(Marker::Name))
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

fn decode_quoted_speech(syntax: &Syntax, text: &str) -> Result<String, Error> {
    let mut words = text.split_whitespace();
    if words.next() != Some(&syntax.character_spelling) {
        return Ok(text.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    let mut decoded = String::new();
    let mut value = 0;
    let mut length = 0;
    for word in words {
        let digit = syntax
            .digit(word)
            .ok_or_else(|| Error::new("Spelled quotes use groups of seven digits.".into()))?;
        value = value * 10 + u32::from(digit);
        length += 1;
        if length == 7 {
            let symbol = char::from_u32(value)
                .ok_or_else(|| Error::new("Invalid character in spelled quotation.".into()))?;
            decoded.push(symbol);
            value = 0;
            length = 0;
        }
    }
    if length != 0 {
        return Err(Error::new(
            "Spelled quotes use groups of seven digits.".into(),
        ));
    }
    Ok(decoded)
}

fn can_pronounce_quote(language: &Language, text: &str) -> bool {
    let syntax = &language.syntax;
    text.split(' ').all(|word| {
        word != syntax.character_spelling
            && !syntax.quotation.iter().any(|marker| marker == word)
            && word.bytes().all(|symbol| symbol.is_ascii_lowercase())
            && language.alphabet.valid_word(word)
    })
}

fn encode_quoted_speech(language: &Language, text: &str) -> String {
    let syntax = &language.syntax;
    let payload = if can_pronounce_quote(language, text) {
        text.into()
    } else {
        let mut words = vec![syntax.character_spelling.as_str()];
        for symbol in text.chars() {
            let encoded = format!("{:07}", u32::from(symbol));
            words.extend(
                encoded
                    .bytes()
                    .map(|symbol| syntax.digits[usize::from(symbol - b'0')].as_str()),
            );
        }
        words.join(" ")
    };
    format!("{} {payload} {}", syntax.quotation[0], syntax.quotation[1])
}

pub(super) fn quote(text: &str) -> String {
    format!("“{}”", text.replace('\\', "\\\\").replace('”', "\\”"))
}

pub(super) fn speech(language: &Language, meaning: &Meaning) -> (String, Option<String>) {
    let spoken = render(language, meaning, true);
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
        Meaning::Text { text } if !can_pronounce_quote(language, text) => {
            quotes.insert(node.into(), text);
        }
        Meaning::Word { arguments, .. } => {
            for argument in arguments {
                collect_spelled_quotes(language, argument, quotes);
            }
        }
        _ => {}
    }
}

pub(super) fn written(language: &Language, meaning: &Meaning) -> Phrase {
    let surface = render(language, meaning, false);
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

fn argument(language: &Language, node: &Meaning, spoken: bool, group: bool) -> Phrase {
    let text = render(language, node, spoken);
    if group && matches!(node, Meaning::Word { arguments, .. } if !arguments.is_empty()) {
        grouped(language, node, text)
    } else {
        text
    }
}

fn frame(language: &Language, node: &Meaning, spoken: bool, negation: Option<Phrase>) -> Phrase {
    let Meaning::Word { root, arguments } = node else {
        unreachable!("frame node")
    };
    let mut parts = vec![argument(language, &arguments[0], spoken, true)];
    parts.extend(negation);
    parts.push(Phrase::from(language.surface(root)).tag(node));
    parts.extend(
        arguments[1..]
            .iter()
            .map(|operand| argument(language, operand, spoken, true)),
    );
    Phrase::join(parts, " ")
}

fn render(language: &Language, meaning: &Meaning, spoken: bool) -> Phrase {
    let literal = match meaning {
        Meaning::Name { name } => {
            let name = if spoken {
                name.replace('-', &format!(" {} ", language.syntax.name_part))
            } else {
                format_name(name, "-")
            };
            return phrase!(
                Phrase::from(language.surface(language.marker(Marker::Name))).tag(meaning),
                " ",
                Phrase::from(name).tag(meaning)
            );
        }
        Meaning::Text { text } if spoken => encode_quoted_speech(language, text),
        Meaning::Text { text } => quote(text),
        Meaning::Number { exact } if spoken => {
            let syntax = &language.syntax;
            if exact.len() == 1 {
                syntax.digits[usize::from(exact.as_bytes()[0] - b'0')].clone()
            } else {
                let sounds = exact
                    .chars()
                    .map(|ch| match ch {
                        '-' => &syntax.minus,
                        '.' => &syntax.decimal,
                        other => {
                            &syntax.digits[other.to_digit(10).expect("validated number") as usize]
                        }
                    })
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("{} {sounds} {}", syntax.number[0], syntax.number[1])
            }
        }
        Meaning::Number { exact } => exact.clone(),
        Meaning::Temporal { value, .. } if spoken => {
            let syntax = &language.syntax;
            let sounds = value
                .chars()
                .map(|ch| {
                    syntax.calendar_marks.get(&ch).unwrap_or_else(|| {
                        &syntax.digits[ch.to_digit(10).expect("validated calendar") as usize]
                    })
                })
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ");
            format!("{} {sounds} {}", syntax.calendar[0], syntax.calendar[1])
        }
        Meaning::Temporal { value, .. } => value.clone(),
        Meaning::BoundEntity => language.surface(language.marker(Marker::Reference)).into(),
        Meaning::QuestionValue { .. } => language.syntax.question_value.clone(),
        Meaning::Word { root, arguments } => {
            let rule = language.word(root);
            let word = Phrase::from(language.surface(root)).tag(meaning);
            let argument = |index: usize, needs_group: bool| {
                argument(language, &arguments[index], spoken, needs_group)
            };
            return match rule.form {
                Form::Value => word,
                Form::Frame => frame(language, meaning, spoken, None),
                Form::Prefix | Form::Utterance => {
                    if rule.marker == Some(Marker::Negation)
                        && let child @ Meaning::Word {
                            root,
                            arguments: child_args,
                        } = &arguments[0]
                        && language.word(root).form == Form::Frame
                        && !matches!(&child_args[0], Meaning::Word { arguments, .. } if !arguments.is_empty())
                    {
                        return frame(language, child, spoken, Some(word));
                    }
                    let mut parts = vec![word];
                    parts.extend((0..arguments.len()).map(|index| argument(index, rule.form == Form::Prefix && matches!(&arguments[index], Meaning::Word { root, .. } if language.word(root).precedence > 0))));
                    Phrase::join(parts, " ")
                }
                Form::Infix | Form::UtteranceInfix => {
                    let left_group = match &arguments[0] {
                        Meaning::Word { root, .. } => {
                            (1..rule.precedence).contains(&language.word(root).precedence)
                        }
                        _ => false,
                    };
                    let right_group = match &arguments[1] {
                        Meaning::Word { root, .. } => {
                            (1..=rule.precedence).contains(&language.word(root).precedence)
                        }
                        _ => false,
                    };
                    phrase!(
                        argument(0, left_group),
                        " ",
                        word,
                        " ",
                        argument(1, right_group)
                    )
                }
                Form::Quantifier => {
                    let body = arguments.last().expect("binder body");
                    let mut parts = vec![word];
                    if arguments.len() == 2 {
                        parts.push(argument(0, true));
                    }
                    parts.push(grouped(language, body, render(language, body, spoken)));
                    Phrase::join(parts, " ")
                }
            };
        }
    };
    Phrase::from(literal).tag(meaning)
}
