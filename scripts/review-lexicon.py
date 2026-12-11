"""Review the Systean dictionary in file order using the native engine."""

import argparse
import fcntl
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WORD_HEADER = re.compile(r"^\[words\.([a-z]+)\][ \t]*(?:#.*)?$", re.MULTILINE)


def run_engine(directory, *args):
    result = subprocess.run(
        [
            "cargo",
            "run",
            "--quiet",
            "--locked",
            "--bin",
            "systean",
            "--",
            "--language",
            str(directory),
            *args,
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode:
        raise ValueError(result.stderr.strip() or "The language engine failed.")
    return result.stdout.strip()


def save_file(path, content):
    file = tempfile.NamedTemporaryFile(
        dir=path.parent, mode="w", encoding="utf-8", delete=False
    )
    temporary = Path(file.name)
    try:
        with file:
            file.write(content)
        if path.exists():
            temporary.chmod(path.stat().st_mode & 0o777)
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def word_span(source, root):
    headers = list(WORD_HEADER.finditer(source))
    for index, header in enumerate(headers):
        if header[1] == root:
            start = header.start()
            end = (
                headers[index + 1].start() if index + 1 < len(headers) else len(source)
            )
            lines = source[start:end].splitlines(keepends=True)
            while not lines[-1].strip() or lines[-1].lstrip().startswith("#"):
                lines.pop()
            return start, start + sum(map(len, lines))
    raise ValueError(f"Cannot find the [words.{root}] heading in the file.")


def edit_word(path, source, root):
    start, end = word_span(source, root)
    command = shlex.split(os.environ.get("VISUAL") or os.environ.get("EDITOR") or "vi")
    if not command:
        raise ValueError("Set VISUAL or EDITOR to an editor command.")

    with tempfile.TemporaryDirectory(prefix="systean-review-") as folder:
        directory = Path(folder)
        draft = directory / f"{root}.toml"
        original = source[start:end]
        draft.write_text(original, encoding="utf-8")
        shutil.copyfile(path.with_name("alphabet.toml"), directory / "alphabet.toml")

        while True:
            subprocess.run([*command, str(draft)], check=True)
            revised = draft.read_text(encoding="utf-8").rstrip("\n") + "\n"
            if revised == original:
                return root
            try:
                edited = tomllib.loads(revised)
                if (
                    set(edited) != {"words"}
                    or not isinstance(edited["words"], dict)
                    or len(edited["words"]) != 1
                ):
                    raise ValueError(
                        "Keep exactly one [words.ROOT] entry in the editor."
                    )
                name, fields = next(iter(edited["words"].items()))
                expected = tomllib.loads(source)
                del expected["words"][root]
                if name in expected["words"]:
                    raise ValueError(f"The spelling {name!r} is already in use.")
                expected["words"][name] = fields
                candidate = source[:start] + revised + source[end:]
                if tomllib.loads(candidate) != expected:
                    raise ValueError(
                        "The edit would affect another entry or the language settings."
                    )
                (directory / "lexicon.toml").write_text(candidate, encoding="utf-8")
                run_engine(directory, "check")
            except ValueError as error:
                print(error, file=sys.stderr)
                if input("[r] Reopen draft  [Enter] Discard: ").strip() == "r":
                    continue
                return root

            if path.read_text(encoding="utf-8") != source:
                raise ValueError(
                    "The lexicon changed while the editor was open. Reopen this entry and retry."
                )
            save_file(path, candidate)
            print(f"Saved {name}.")
            if name != root:
                print(f"Update any examples or documentation that still use {root}.")
            return name


def fingerprint(word):
    return hashlib.sha256(json.dumps(word, sort_keys=True).encode("utf-8")).hexdigest()


def roots_examples(directory):
    path = directory / "corpus" / "roots.tsv"
    if not path.exists():
        return {}
    return dict(
        line.split("\t", 1)
        for line in path.read_text(encoding="utf-8").splitlines()
        if line and not line.startswith("#")
    )


def review(directory, root):
    path = directory / "lexicon.toml"
    state = directory / ".lexicon-review.json"
    approvals = json.loads(state.read_text(encoding="utf-8")) if state.exists() else {}
    source = None
    while True:
        current = path.read_text(encoding="utf-8")
        if current != source:
            source = current
            words = tomllib.loads(source)["words"]
            roots = list(words)
            examples = roots_examples(directory)
            verified = {
                name
                for name, word in words.items()
                if approvals.get(name) == fingerprint(word)
            }
        if root is None:
            root = next((name for name in roots if name not in verified), None)
            if root is None:
                print(f"All {len(roots):,} entries are reviewed.")
                return
        if root not in words:
            raise ValueError(f"No entry named {root!r}.")
        index = roots.index(root)
        marker = " · reviewed" if root in verified else ""
        print(
            f"\n{index + 1:,}/{len(roots):,}  {root}{marker}  ({len(verified):,} approved)"
        )
        start, end = word_span(source, root)
        print(source[start:end].rstrip())
        example = examples.get(root)
        if example:
            print(f"Example: {example}")
        action, _, argument = (
            input(
                "[Enter] Approve  [e] Edit  [v] Verify example  [n] Skip  [p] Previous  [g ROOT] Go to  [q] Quit\n> "
            )
            .strip()
            .partition(" ")
        )
        try:
            if action == "q":
                return
            if action == "e":
                root = edit_word(path, source, root)
            elif action == "v":
                sentence = argument.strip() or example
                if not sentence:
                    print("Enter v followed by a Systean expression to check it.")
                    continue
                analyses = json.loads(
                    run_engine(directory, "analyze-text", "--", sentence)
                )
                for analysis in analyses:
                    for field in ("written", "pronunciation", "english"):
                        print(f"{field.capitalize()}: {analysis[field]}")
            elif action == "p":
                root = roots[max(index - 1, 0)]
            elif action == "g" and argument.strip() in words:
                root = argument.strip()
            elif action in ("", "n"):
                if action == "":
                    approvals[root] = fingerprint(words[root])
                    save_file(
                        state,
                        json.dumps(approvals, ensure_ascii=False, indent=2) + "\n",
                    )
                    verified.add(root)
                if index + 1 == len(roots):
                    print(
                        f"End of lexicon. {len(verified):,}/{len(roots):,} entries approved."
                    )
                    return
                root = roots[index + 1]
            else:
                print(
                    "Choose one of the displayed commands, or type g followed by an existing root."
                )
        except (ValueError, OSError, subprocess.SubprocessError) as error:
            print(error, file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--language", type=Path, default=ROOT / "language", metavar="DIRECTORY"
    )
    parser.add_argument(
        "--from", dest="first", metavar="ROOT", help="Start at this root."
    )
    args = parser.parse_args()
    directory = args.language.resolve()
    try:
        with (directory / ".lexicon-review.lock").open("a", encoding="utf-8") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                parser.exit(1, "This lexicon already has a review session open.\n")
            review(directory, args.first)
    except (EOFError, KeyboardInterrupt):
        print()
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
