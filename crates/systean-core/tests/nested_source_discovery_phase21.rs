use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use systean_core::language::LanguagePackage;
use systean_core::spec::{TypedCompileError, compile_typed_sources};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_language_copy() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "systean-phase21-nested-{}-{nonce}",
        std::process::id(),
    ));
    copy_tree(&repository().join("language"), &root);
    root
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
fn nested_typed_sources_are_both_compiled_and_fingerprinted() {
    let root = temp_language_copy();
    let nested = root.join("typed/nested");
    fs::create_dir_all(&nested).unwrap();
    fs::rename(root.join("typed/effects.semsys"), nested.join("effects.semsys")).unwrap();

    let language = LanguagePackage::load(&root)
        .expect("moving a typed module into a subdirectory must preserve whole-package compilation");

    assert_eq!(language.typed_semantics().effect_programs().count(), 10,
        "nested effects.semsys must be part of semantic compilation");
    assert!(language.provenance().sources.iter().any(|source| {
        source.path == "typed/nested/effects.semsys"
    }), "the exact nested typed source must also be part of package provenance");
    assert!(!language.provenance().sources.iter().any(|source| {
        source.path == "typed/effects.semsys"
    }));

    let paths = language.provenance().sources.iter().map(|source| source.path.as_str()).collect::<Vec<_>>();
    assert!(paths.windows(2).all(|pair| pair[0] <= pair[1]),
        "normative source discovery must be deterministic and path-sorted");

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_logical_source_paths_are_rejected_after_path_normalization() {
    let errors = compile_typed_sources([
        ("typed/feature.semsys".to_owned(), "type Entity;".to_owned()),
        ("typed/./feature.semsys".to_owned(), "type Proposition;".to_owned()),
    ])
    .expect_err("one logical module path must not enter compilation twice");

    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::DuplicateSource(source) if source == "typed/feature.semsys"
    )), "unexpected errors: {errors:#?}");
}
