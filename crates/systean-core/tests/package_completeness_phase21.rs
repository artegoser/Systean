use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use systean_core::language::{LanguageError, LanguagePackage};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_language_copy(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "systean-phase21-package-{label}-{}-{nonce}",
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
fn revision_20_versioned_constructor_cannot_skip_documentation() {
    let manifest = std::fs::read_to_string(repository().join("language/package.toml")).unwrap();
    let error = LanguagePackage::from_versioned_sources_full(
        &manifest,
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        &[],
        &[],
        "",
        "",
    )
    .expect_err("revision 20 package must reject missing documentation before later compilation stages");

    assert!(matches!(
        error,
        LanguageError::Documentation(message) if message.contains("revision 20+")
    ));
}

#[test]
fn wasm_uses_the_same_complete_versioned_constructor_without_post_attach() {
    let source = std::fs::read_to_string(repository().join("crates/systean-wasm/src/lib.rs")).unwrap();
    let build = std::fs::read_to_string(repository().join("crates/systean-wasm/build.rs")).unwrap();
    assert!(source.contains("from_versioned_sources_full"));
    assert!(source.contains("EMBEDDED_TYPED_SOURCES"));
    assert!(source.contains("EMBEDDED_DOCUMENTATION_SOURCES"));
    assert!(!source.contains("with_documentation_sources"),
        "WASM must not construct an incomplete current-revision package and attach docs afterward");
    assert!(!source.contains("typed/core.semsys"),
        "WASM must not maintain a hand-written typed source inventory");
    assert!(build.contains("source_discovery::typed_semantic_files"));
    assert!(build.contains("source_discovery::documentation_files"));
}

#[test]
fn validation_report_records_all_compiled_current_language_layers() {
    let language = LanguagePackage::load(repository().join("language")).unwrap();
    let report = language.validation_report();

    assert_eq!(report.typed_symbols, language.typed_semantics().symbols().count());
    assert_eq!(report.surface_rules, language.typed_semantics().surface_rules().count());
    assert_eq!(report.effect_programs, language.typed_semantics().effect_programs().count());
    assert_eq!(report.typed_units, language.typed_semantics().units().count());
    assert_eq!(report.documentation_entries, language.documentation().len());
    assert!(report.typed_symbols > 0);
    assert!(report.surface_rules > 0);
    assert!(report.effect_programs > 0);
    assert!(report.documentation_entries > 0);
}

#[test]
fn current_revision_native_package_cannot_omit_required_effect_programs() {
    let root = temp_language_copy("missing-effects");
    fs::remove_file(root.join("typed/effects.semsys")).unwrap();

    let error = LanguagePackage::load(&root)
        .expect_err("a current-revision package without normative effect programs must not validate");
    let rendered = error.to_string();
    assert!(
        rendered.contains("default effect") || rendered.contains("effect"),
        "missing effects should fail at the typed/pragmatic package gate, got: {rendered}"
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn current_revision_native_package_cannot_omit_documentation_directory() {
    let root = temp_language_copy("missing-docs");
    fs::remove_dir_all(root.join("docs")).unwrap();

    let error = LanguagePackage::load(&root)
        .expect_err("a current-revision package without documentation must not validate");
    assert!(matches!(error, LanguageError::Documentation(_)));

    fs::remove_dir_all(root).unwrap();
}
