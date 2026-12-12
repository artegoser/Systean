use std::process::{Command, Output};

fn systean(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_systean"))
        .args(args)
        .output()
        .expect("run CLI")
}

#[test]
fn clap_generates_help_and_validates_commands() {
    let help = systean(&["--help"]);
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("Usage:"));
    assert!(help.contains("--language <DIRECTORY>"));

    for args in [["english"].as_slice(), ["enlgish"].as_slice()] {
        let output = systean(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn commands_accept_quoted_or_separate_words_and_keep_aliases() {
    let args: &[&[&str]] = &[&["english", "mi vedi tu"], &["english", "mi", "vedi", "tu"]];
    for args in args {
        let output = systean(args);
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "I see you.\n");
    }
    let current = systean(&["analyze", "kes tu audi mi"]);
    let alias = systean(&["syntax", "analyze", "kes tu audi mi"]);
    assert!(current.status.success() && alias.status.success());
    assert_eq!(current.stdout, alias.stdout);

    let negative = systean(&["english", "-2.5", "m"]);
    assert!(negative.status.success());
    assert_eq!(String::from_utf8(negative.stdout).unwrap(), "-2.5 meters\n");
}

#[test]
fn analyze_text_resolves_references_and_keeps_quoted_punctuation() {
    let result = systean(&["analyze-text", "Na Vera vedi na Niko. Tara gov “Sal!”"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let parts: Vec<serde_json::Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0]["english"], "Vera sees Niko.");
    assert_eq!(parts[1]["english"], "Niko says “Sal!”.");
    assert!(
        parts[1]["pronunciation"]
            .as_str()
            .unwrap()
            .starts_with("ˈtara ")
    );
}

#[test]
fn sentence_endings_preserve_the_grammar_token_limit() {
    let body = format!("Mi viv{}", " va viv".repeat(511));
    let bare = systean(&["analyze", &body]);
    assert!(
        bare.status.success(),
        "{}",
        String::from_utf8_lossy(&bare.stderr)
    );

    let written = systean(&["analyze", &format!("{body}.")]);
    assert!(written.status.success());
    assert_eq!(bare.stdout, written.stdout);

    let speech = systean(&["speak", &body]);
    assert!(speech.status.success());
    let phonemes = String::from_utf8(speech.stdout).unwrap();
    let heard = systean(&["hear", &format!("{} du", phonemes.trim())]);
    assert!(heard.status.success());
    assert_eq!(bare.stdout, heard.stdout);

    let too_long = systean(&["analyze", &format!("Ver {body}.")]);
    assert_eq!(too_long.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&too_long.stderr).contains("at most 1024 grammar tokens"));
}

#[test]
fn ariadne_marks_the_input_and_explains_the_error() {
    for (command, input, location, message) in [
        (
            "analyze",
            "Mi gov “Привет” zorf",
            "input:1:17",
            "Unexpected word",
        ),
        ("analyze", "Mi amori", "input:1:9", "Missing Entity"),
        (
            "analyze",
            "mi amori tu 1.5",
            "input:1:13",
            "outside the domain of Intensity",
        ),
        ("hear", "/mi ˈvedi ʐɔ/", "input:1:11", "Unsupported sound"),
    ] {
        let output = systean(&[command, "--", input]);
        let diagnostics = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{diagnostics}");
        assert!(diagnostics.contains(input), "{diagnostics}");
        assert!(diagnostics.contains(location), "{diagnostics}");
        assert!(diagnostics.contains(message), "{diagnostics}");
    }
}

fn translate_stdin(text: &str) -> Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_systean"))
        .args(["translate", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn translate_keeps_layout_and_resolves_across_lines() {
    let output = translate_stdin(
        "\u{feff}# Sample\r\n> Note\r\n---\r\nNa Vera vedi na Niko.\r\n\r\n*Tara gov “Sal!”.*\r\n— Kes tu vedi mi?\r\n— Yesa. Kniga. Mi vosa 1.5 euro tu.",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "# Sample\r\n> Note\r\n---\r\nVera sees Niko.\r\n\r\n*Niko says “Sal!”.*\r\n— Do you see me?\r\n— Yes. A book. I owe you 1.5 euros."
    );
}

#[test]
fn english_and_translate_allow_explicit_style_selection() {
    let source = "Mi ne timor tu.";
    for (args, expected) in [
        (vec!["english", source], "I do not feel fear of you."),
        (
            vec!["english", "--style", "natural", source],
            "I do not fear you.",
        ),
        (
            vec!["english", "--style", "exact", source],
            "I do not feel fear of you.",
        ),
    ] {
        let output = systean(&args);
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
    }
    assert_eq!(translate_stdin(source).stdout, b"I do not fear you.");
    assert!(
        !systean(&["translate", "--style", "unknown", "-"])
            .status
            .success()
    );
}

#[test]
fn translate_reports_source_position_without_partial_output() {
    let output = translate_stdin("Mi vedi tu.\n\n— *Mi gov “Да”. Mi vedi zorf.*");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("-:3:25:"), "{error}");
    assert!(error.contains("zorf"));
}

#[test]
fn translate_reads_the_documented_example() {
    let output = Command::new(env!("CARGO_BIN_EXE_systean"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["translate", "examples/crime-and-punishment-1.md"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("One evening in early July, Sankt Peterburg is sweltering."));
    assert!(text.contains("He leaves his cramped garret"));
    assert!(text.contains("He counted off 730 steps"));
    let exact = Command::new(env!("CARGO_BIN_EXE_systean"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args([
            "translate",
            "--style",
            "exact",
            "examples/crime-and-punishment-1.md",
        ])
        .output()
        .unwrap();
    assert!(
        exact.status.success(),
        "{}",
        String::from_utf8_lossy(&exact.stderr)
    );
    let explicit = String::from_utf8(exact.stdout).unwrap();
    assert!(explicit.contains("Raskolnikov counted off 730 steps"));
    assert_eq!(explicit.lines().count(), text.lines().count());
    assert!(text.contains("1.15 imperial rubles remain."));
    assert!(text.lines().last().unwrap().contains("a stranger"));
}

#[test]
fn translate_writes_a_new_file_and_preserves_existing_files() {
    let dir = std::env::temp_dir().join(format!("systean-translate-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let source = dir.join("text.sy");
    let target = dir.join("text.en");
    std::fs::write(&source, "Mi vedi tu.").unwrap();
    let input = source.to_str().unwrap();
    let output = systean(&["translate", input, "-o", target.to_str().unwrap()]);
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "I see you.");
    let output = systean(&["translate", input, "--output", input]);
    assert!(!output.status.success());
    assert_eq!(std::fs::read_to_string(&source).unwrap(), "Mi vedi tu.");
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(target).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
