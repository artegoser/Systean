#!/usr/bin/env sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

if [ ! -f "$ROOT/crates/systean-wasm/Cargo.toml" ] || [ ! -f "$ROOT/language/lexicon.toml" ]; then
    echo "The WASM build needs the repository's crates/ and language/ directories." >&2
    exit 1
fi

if [ "${VERCEL:-}" = 1 ]; then
    if ! command -v rustup >/dev/null 2>&1; then
        installer=$(mktemp)
        trap 'rm -f -- "$installer"' EXIT
        curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location \
            --output "$installer" https://sh.rustup.rs
        sh "$installer" -y --default-toolchain none --no-modify-path
    fi
    export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
    rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown --no-self-update
    export RUSTUP_TOOLCHAIN=stable
    stable_bin=$(dirname "$(rustup which rustc)")
    export PATH="$stable_bin:$PATH"
    rustc --version
elif command -v rustup >/dev/null 2>&1; then
    rustup target add wasm32-unknown-unknown >/dev/null
fi

if ! command -v wasm-pack >/dev/null 2>&1; then
    echo "wasm-pack not found; installing wasm-pack 0.15.1..." >&2
    cargo install wasm-pack --version 0.15.1 --locked
fi

cd "$ROOT/crates/systean-wasm"
wasm-pack build . \
    --target web \
    --out-dir ../../site/src/lib/wasm/pkg \
    --release \
    --no-opt
