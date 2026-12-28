#!/usr/bin/env bash
# Counts the lines of code, for the badge in the README: Rust, shaders, Python, shell and JavaScript, tests too.
# Blank lines, lines that are only a comment, and vendor/, which others wrote, don't count.
set -euo pipefail
cd "$(dirname "$0")/.."
git ls-files -z -- '*.rs' '*.wesl' '*.wgsl' '*.py' '*.sh' '*.js' '*.mjs' ':!vendor' |
  xargs -0 awk '
    FNR == 1 { comment = FILENAME ~ /\.(py|sh)$/ ? "^[[:space:]]*#" : "^[[:space:]]*//" }
    NF && $0 !~ comment { lines++ }
    END { print lines }' |
  awk '{ sum += $1 } END { print sum }'
