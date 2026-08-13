use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Return the exact recursive `.semsys` source set owned by `language/typed`.
/// All semantic compilation, provenance, snapshots, and diagnostics should derive
/// their typed source inventory from this function so nested modules cannot be
/// fingerprinted without also being compiled (or vice versa).
pub(crate) fn typed_semantic_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    files_with_extension(root, "semsys")
}

/// Return the exact recursive `.sydoc` source set owned by `language/docs`.
/// Native and embedded/WASM package construction consume the same helper.
pub(crate) fn documentation_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    files_with_extension(root, "sydoc")
}

/// Return package-level normative files. The typed subtree is delegated to
/// `typed_semantic_files`, making provenance use exactly the same recursive set
/// as the semantic compiler. `legacy/` remains archival migration input only.
pub(crate) fn normative_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut output = Vec::new();
    collect_non_typed_normative(root, root, &mut output)?;
    let typed = root.join("typed");
    if typed.is_dir() {
        output.extend(typed_semantic_files(&typed)?);
    }
    output.sort();
    Ok(output)
}

fn files_with_extension(root: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut output = Vec::new();
    collect_with_extension(root, extension, &mut output)?;
    output.sort();
    Ok(output)
}

fn collect_with_extension(
    current: &Path,
    extension: &str,
    output: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_with_extension(&path, extension, output)?;
        } else if file_type.is_file()
            && path.extension().and_then(|value| value.to_str()) == Some(extension)
        {
            output.push(path);
        }
    }
    Ok(())
}

fn collect_non_typed_normative(
    package_root: &Path,
    current: &Path,
    output: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            let relative = path.strip_prefix(package_root).unwrap_or(&path);
            let top_level = relative.components().next().and_then(|component| component.as_os_str().to_str());
            if matches!(top_level, Some("legacy" | "typed")) {
                continue;
            }
            collect_non_typed_normative(package_root, &path, output)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let extension = path.extension().and_then(|value| value.to_str());
        if matches!(extension, Some("toml" | "semsys" | "tsv")) {
            output.push(path);
        }
    }
    Ok(())
}
