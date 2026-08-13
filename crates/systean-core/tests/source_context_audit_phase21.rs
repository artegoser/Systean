use std::fs;
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn production_boundaries_do_not_keep_manual_typed_source_inventories() {
    let language = fs::read_to_string(repository().join("crates/systean-core/src/language.rs")).unwrap();
    let compiler = fs::read_to_string(repository().join("crates/systean-core/src/compiler.rs")).unwrap();
    let documentation = fs::read_to_string(repository().join("crates/systean-core/src/documentation.rs")).unwrap();
    let wasm = fs::read_to_string(repository().join("crates/systean-wasm/src/lib.rs")).unwrap();
    let wasm_build = fs::read_to_string(repository().join("crates/systean-wasm/build.rs")).unwrap();

    assert!(language.contains("typed_semantic_files(&path)"));
    assert!(compiler.contains("normative_files(root)"));
    assert!(documentation.contains("documentation_files(root)"));
    assert!(wasm_build.contains("source_discovery::typed_semantic_files"));
    assert!(wasm_build.contains("source_discovery::documentation_files"));

    for hardcoded in [
        "TYPED_CORE",
        "TYPED_LEXICON",
        "TYPED_EFFECTS",
        "TYPED_UNITS",
        "typed/core.semsys\", TYPED",
    ] {
        assert!(!wasm.contains(hardcoded), "WASM keeps a manual typed source entry `{hardcoded}`");
    }
}

#[test]
fn audit_document_explicitly_separates_whole_package_and_fragment_compilers() {
    let audit = fs::read_to_string(repository().join("docs/PHASE_21_CONTEXT_AUDIT.md")).unwrap();
    assert!(audit.contains("## Whole-package paths"));
    assert!(audit.contains("## Explicit fragment paths"));
    assert!(audit.contains("synthetic revision-0"));
    assert!(audit.contains("do not establish released-package compatibility"));
    assert!(audit.contains("A fragment failure caused by an omitted dependency is a fixture error"));
}

#[test]
fn whole_package_parity_and_extension_tests_use_the_shared_recursive_author_inventory() {
    let workbench = fs::read_to_string(repository().join("crates/systean-core/tests/workbench_phase17.rs")).unwrap();
    let effects = fs::read_to_string(repository().join("crates/systean-core/tests/effects_phase19.rs")).unwrap();

    assert!(workbench.contains("discover_typed_source_paths"));
    assert!(workbench.contains("discover_documentation_source_paths"));
    assert!(!workbench.contains("let core = read(\"typed/core.semsys\")"));
    assert!(effects.contains("discover_typed_source_paths"));
    assert!(!effects.contains("read_dir(root.join(\"typed\"))"));
}
