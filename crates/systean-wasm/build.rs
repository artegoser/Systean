use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "../systean-core/src/source_discovery.rs"]
mod source_discovery;

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let language_root = manifest_dir.join("../../language");
    let typed_root = language_root.join("typed");
    let docs_root = language_root.join("docs");

    println!("cargo:rerun-if-changed={}", typed_root.display());
    println!("cargo:rerun-if-changed={}", docs_root.display());

    let typed = source_discovery::typed_semantic_files(&typed_root)
        .expect("discover recursive typed semantic sources");
    let docs = source_discovery::documentation_files(&docs_root)
        .expect("discover recursive documentation sources");

    let mut generated = String::new();
    emit_sources(
        &mut generated,
        "EMBEDDED_TYPED_SOURCES",
        &language_root,
        &typed,
    );
    emit_sources(
        &mut generated,
        "EMBEDDED_DOCUMENTATION_SOURCES",
        &language_root,
        &docs,
    );

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("embedded_language_sources.rs"), generated)
        .expect("write embedded language source inventory");
}

fn emit_sources(output: &mut String, name: &str, root: &Path, paths: &[PathBuf]) {
    output.push_str(&format!("const {name}: &[(&str, &str)] = &[\n"));
    for path in paths {
        let relative = path
            .strip_prefix(root)
            .expect("embedded source under language root")
            .to_string_lossy()
            .replace('\\', "/");
        let source = fs::read_to_string(path).expect("read embedded language source");
        output.push_str(&format!("    ({relative:?}, {source:?}),\n"));
    }
    output.push_str("];\n");
}
