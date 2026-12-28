#!/usr/bin/env bash
# Puts cargo-nextest where cargo finds it: https://nexte.st, one file, always the same version.
set -euo pipefail

version=0.9.154
case "$RUNNER_OS" in
  Linux) system=linux sum=4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31 ;;
  macOS) system=mac sum=0418664e66de28e13d9e2cf8c3e0db947b2f59c6d5133c593538aef4e23f4ca8 ;;
  Windows) system=windows-tar sum=f87b8ed439cdcee1a9d623a9535babf964ab02854904c8a25380d8bded267b40 ;;
esac

file="$RUNNER_TEMP/nextest.tar.gz"
curl --fail --silent --show-error --location --retry 5 --retry-all-errors --output "$file" "https://get.nexte.st/$version/$system"
if command -v sha256sum > /dev/null; then got=$(sha256sum < "$file"); else got=$(shasum -a 256 < "$file"); fi
if [[ "${got%% *}" != "$sum" ]]; then
  echo "This is not the cargo-nextest $version that is expected here: ${got%% *}" >&2
  exit 1
fi
cd "$RUNNER_TEMP"
mkdir -p "$HOME/.cargo/bin"
tar -xzf nextest.tar.gz -C "$HOME/.cargo/bin"
cargo nextest --version
