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
    let current = systean(&["analyze", "ke tu audi mi"]);
    let alias = systean(&["syntax", "analyze", "ke tu audi mi"]);
    assert!(current.status.success() && alias.status.success());
    assert_eq!(current.stdout, alias.stdout);

    let negative = systean(&["english", "-2.5", "m"]);
    assert!(negative.status.success());
    assert_eq!(String::from_utf8(negative.stdout).unwrap(), "-2.5 meters\n");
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
        ("analyze", "Mi amori tu", "input:1:12", "Missing Intensity"),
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
