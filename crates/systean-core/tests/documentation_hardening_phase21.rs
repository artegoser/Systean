use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use systean_core::language::LanguagePackage;

fn language_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../language")
}

fn temp_language_copy(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let target = std::env::temp_dir().join(format!("systean-{label}-{}-{nonce}", std::process::id()));
    copy_tree(&language_root(), &target);
    target
}

fn copy_tree(source: &Path, target: &Path) {
    fs::create_dir_all(target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let source_path = entry.path();
        let target_path = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&source_path, &target_path);
        } else {
            fs::copy(source_path, target_path).unwrap();
        }
    }
}

#[test]
fn generic_documentation_compiler_contains_no_systean_specific_fixture_vocabulary() {
    let source = include_str!("../src/documentation.rs");
    for forbidden in [
        "Term::Const(\"sol\"",
        "(\"prun\",",
        "(\"habit\",",
        "(\"prop\",",
        "process_of(content = mov",
        "activity_of(content = mov",
        "viv(entity = sol)",
    ] {
        assert!(
            !source.contains(forbidden),
            "generic documentation compiler must not contain hidden Systean fixture `{forbidden}`"
        );
    }
}

#[test]
fn documentation_fixture_is_explicit_normative_source_data() {
    let docs = fs::read_to_string(language_root().join("docs/en.sydoc")).unwrap();
    assert!(docs.contains("fixture {"));
    assert!(docs.contains("semantic_context \"speaker\" \"sol\";"));
    assert!(docs.contains("surface_context \"now\" \"2026-08-12T00:00:00Z\";"));
    assert!(docs.contains("alias \"prun\" \"process_of(content = mov(mover = sol))\";"));
}

#[test]
fn documentation_example_must_exercise_the_documented_root() {
    let root = temp_language_copy("docs-unrelated-example");
    let docs_path = root.join("docs/en.sydoc");
    let docs = fs::read_to_string(&docs_path).unwrap();
    let old = r#"  example "sol vid sol";
  expect_semantics """
    vid(observed = sol, observer = sol)
  """;"#;
    let new = r#"  example "sol";
  expect_semantics """
    sol
  """;"#;
    assert!(docs.contains(old), "vid documentation fixture changed unexpectedly");
    fs::write(&docs_path, docs.replacen(old, new, 1)).unwrap();

    let error = LanguagePackage::load(&root).expect_err("unrelated documentation example must fail");
    let message = error.to_string();
    assert!(message.contains("does not exercise the documented root"), "{message}");
    assert!(message.contains("`vid`"), "{message}");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn removing_explicit_context_fixture_breaks_context_examples_instead_of_falling_back_to_rust_defaults() {
    let root = temp_language_copy("docs-no-context");
    let docs_path = root.join("docs/en.sydoc");
    let docs = fs::read_to_string(&docs_path).unwrap();
    let start = docs.find("fixture {").expect("fixture block");
    let relative_end = docs[start..].find("}\n").expect("fixture closing brace");
    let end = start + relative_end + 2;
    let mut without_fixture = docs.clone();
    without_fixture.replace_range(start..end, "");
    fs::write(&docs_path, without_fixture).unwrap();

    let error = LanguagePackage::load(&root).expect_err("context examples require declared fixture data");
    let message = error.to_string();
    assert!(
        message.contains("documentation example") || message.contains("context"),
        "{message}"
    );

    let _ = fs::remove_dir_all(root);
}
