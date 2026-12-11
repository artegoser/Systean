use std::fmt;
use std::io::{self, BufRead, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use ariadne::{Config, IndexType, Label, Report, ReportKind};
use clap::{Args, Parser, Subcommand};
use systean_core::{Error as LanguageError, Language};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Parser)]
#[command(version, about = "Write, speak, and translate Systean")]
struct Cli {
    /// Read alphabet.toml and lexicon.toml from this directory.
    #[arg(long, global = true, value_name = "DIRECTORY")]
    language: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate the alphabet, grammar markers, and dictionary.
    Check,
    /// Show a written expression's formal meaning, English, and pronunciation.
    Analyze(Source),
    /// Analyze a passage as a JSON array, resolving references between sentences.
    AnalyzeText(Source),
    /// Translate a written expression into English.
    English(Source),
    /// Render a written expression as Systean phonemes.
    Speak(Source),
    /// Analyze an expression from Systean phonemes.
    Hear(Source),
    /// Transcribe Systean letters into phonemes.
    Pronounce(Source),
    /// Transcribe Systean phonemes into letters.
    Spell(Source),
    /// Analyze a document, with one written expression per line of standard input.
    Discourse,
    #[command(hide = true)]
    Syntax {
        #[command(subcommand)]
        command: SyntaxCommand,
    },
    #[command(hide = true)]
    Phonology {
        #[command(subcommand)]
        command: PhonologyCommand,
    },
}

#[derive(Subcommand)]
enum SyntaxCommand {
    Check,
    Analyze(Source),
}

#[derive(Subcommand)]
enum PhonologyCommand {
    Check,
    Pronounce(Source),
    Spell(Source),
}

#[derive(Args)]
struct Source {
    /// An expression, either in one quoted argument or as separate words.
    #[arg(required = true, num_args = 1.., allow_negative_numbers = true, value_name = "EXPRESSION")]
    words: Vec<String>,
}

impl Source {
    fn evaluate<T>(
        &self,
        operation: impl FnOnce(&str) -> std::result::Result<T, LanguageError>,
    ) -> Result<T> {
        let input = self.words.join(" ");
        operation(&input).map_err(|error| InputError { input, error }.into())
    }
}

#[derive(Debug)]
struct InputError {
    input: String,
    error: LanguageError,
}

impl fmt::Display for InputError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(out)
    }
}

impl std::error::Error for InputError {}

fn report(input: &str, error: &LanguageError) {
    if input.is_empty() {
        eprintln!("{error}");
        return;
    }
    let span = error.span().unwrap_or(0..input.len());
    let config = Config::default()
        .with_index_type(IndexType::Byte)
        .with_color(io::stderr().is_terminal());
    let report = Report::build(ReportKind::Error, ("input", span.clone()))
        .with_config(config)
        .with_message("Cannot analyze Systean")
        .with_label(Label::new(("input", span)).with_message(error.to_string()))
        .finish();
    if report
        .eprint(("input", ariadne::Source::from(input)))
        .is_err()
    {
        eprintln!("{error}");
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if let Some(error) = error.downcast_ref::<InputError>() {
                report(&error.input, &error.error);
            } else {
                eprintln!("{error}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let language = match cli.language {
        Some(path) => Language::from_directory(path)?,
        None => Language::standard()?,
    };
    match cli.command {
        Command::Check
        | Command::Syntax {
            command: SyntaxCommand::Check,
        }
        | Command::Phonology {
            command: PhonologyCommand::Check,
        } => {
            println!("Systean lexicon OK ({} words).", language.words().len());
        }
        Command::Analyze(source)
        | Command::Syntax {
            command: SyntaxCommand::Analyze(source),
        } => {
            println!(
                "{}",
                serde_json::to_string_pretty(&source.evaluate(|text| language.analyze(text))?)?
            );
        }
        Command::AnalyzeText(source) => {
            let parts = source.evaluate(|text| language.inspect_text(text, false))?;
            let analyses = parts
                .into_iter()
                .map(|part| part.analysis)
                .collect::<Vec<_>>();
            println!("{}", serde_json::to_string_pretty(&analyses)?);
        }
        Command::English(source) => println!(
            "{}",
            source.evaluate(|text| language.analyze(text))?.english
        ),
        Command::Speak(source) => println!(
            "{}",
            source
                .evaluate(|text| language.analyze(text))?
                .pronunciation
        ),
        Command::Hear(source) => {
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &source.evaluate(|text| language.analyze_spoken(text))?
                )?
            );
        }
        Command::Pronounce(source)
        | Command::Phonology {
            command: PhonologyCommand::Pronounce(source),
        } => {
            println!(
                "{}",
                source.evaluate(|text| language.alphabet().pronounce(text))?
            );
        }
        Command::Spell(source)
        | Command::Phonology {
            command: PhonologyCommand::Spell(source),
        } => {
            println!(
                "{}",
                source.evaluate(|text| language.alphabet().spell(text))?
            );
        }
        Command::Discourse => analyze_lines(&language)?,
    }
    Ok(())
}

fn analyze_lines(language: &Language) -> Result<()> {
    let mut discourse = language.discourse();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match discourse.analyze(&line) {
            Ok(result) => println!("{}\n{}", result.written, result.english),
            Err(error) => report(&line, &error),
        }
    }
    Ok(())
}
