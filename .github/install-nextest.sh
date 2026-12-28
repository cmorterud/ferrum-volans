#!/usr/bin/env bash
# Puts cargo-nextest where cargo finds it: https://nexte.st, one file, always the same version.
set -euo pipefail
for s in linux mac windows-tar; do echo "$s $(curl -sSfL https://get.nexte.st/0.9.154/$s | (sha256sum || shasum -a 256))"; done

version=0.9.154
case "$RUNNER_OS" in
  Linux) system=linux sum=TODO ;;
  macOS) system=mac sum=TODO ;;
  Windows) system=windows-tar sum=TODO ;;
esac

file="$RUNNER_TEMP/nextest.tar.gz"
curl --fail --silent --show-error --location --retry 5 --retry-all-errors --output "$file" "https://get.nexte.st/$version/$system"
if command -v sha256sum > /dev/null; then got=$(sha256sum < "$file"); else got=$(shasum -a 256 < "$file"); fi
if [[ "${got%% *}" != "$sum" ]]; then
  echo "This is not the cargo-nextest $version that is expected here: ${got%% *}" >&2
fi
cd "$RUNNER_TEMP"
mkdir -p "$HOME/.cargo/bin"
tar -xzf nextest.tar.gz -C "$HOME/.cargo/bin"
cargo nextest --version
