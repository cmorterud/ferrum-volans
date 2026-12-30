#!/usr/bin/env bash
# Builds the game for a browser into a folder:
#
#     scripts/browser/build.sh FOLDER [--names] [--bare]
#
# Then run `python3 -m http.server 8200` in it and open http://localhost:8200/?--arena+colony in Chrome. What stands on the
# command line of the desktop game stands behind the question mark here, with a plus between the words.
# --names keeps the names of functions, for a look at where the time goes. --bare leaves out the models and pictures.
set -euo pipefail
cd "$(dirname "$0")/../.."
to="${1:?where to}"
names=--remove-name-section art=yes
for word in "${@:2}"; do
    case "$word" in
        --names) names=--keep-debug ;;
        --bare) art=no ;;
        *) echo "what is $word?" >&2 && exit 2 ;;
    esac
done
rustup target add wasm32-unknown-unknown
cargo build --locked --profile web --target wasm32-unknown-unknown -p mech-app -p mech-speakers
made="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web"

# What ties the program to the page has to be of the same version as the library in it.
version="$(grep -A1 'name = "wasm-bindgen"' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')"
tool="${made}/wasm-bindgen-$version"
if [ ! -x "$tool/wasm-bindgen" ]; then
    case "$(uname -s)-$(uname -m)" in
        Darwin-arm64) for=aarch64-apple-darwin ;;
        Darwin-*) for=x86_64-apple-darwin ;;
        *) for=x86_64-unknown-linux-musl ;;
    esac
    mkdir -p "$tool"
    curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/wasm-bindgen-$version-$for.tar.gz" |
        tar xz --strip-components=1 -C "$tool"
fi
mkdir -p "$to"
"$tool/wasm-bindgen" --target web --no-typescript $names --out-dir "$to" --out-name mech-app "$made/mech-app.wasm"
cp "$made/mech_speakers.wasm" web/* "$to/"
if [ "$art" = yes ]; then
    mkdir -p "$to/assets/mech_art"
    cp -R crates/mech-assets/assets/models crates/mech-assets/assets/textures "$to/assets/mech_art/"
fi
du -sh "$to"
