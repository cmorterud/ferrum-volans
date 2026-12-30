#!/usr/bin/env bash
# Tests the simulation in pieces that run side by side: "short" is everything but the long fights, "long" is those, and
# "long 1", "long 2" and "long 3" are the thirds of them. Which are long is in long-fights.txt.
#
# cargo-nextest runs the tests of all programs together, where `cargo test` finishes one program before it begins the next and
# leaves the processor idle meanwhile. See install-nextest.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

# The tests listed for a part, or all that are listed, as a filter for nextest and as the programs to build.
filter='none()'
programs=()
while read -r part program test; do
  if [[ -z "$part" || "$part" == \#* ]]; then continue; fi
  if [[ -n "${2:-}" && "$part" != "$2" ]]; then continue; fi
  filter+=" | (binary(=$program) & test(=$test))"
  if [[ " ${programs[*]-} " != *" $program "* ]]; then programs+=("$program"); fi
done < <(tr -d '\r' < .github/long-fights.txt)

case "${1:-}" in
  short)
    cargo nextest run --locked --cargo-profile ci -p mech-sim --no-fail-fast -E "not ($filter)"
    # nextest leaves out the examples in comments.
    cargo test --locked --profile ci -p mech-sim --doc
    ;;
  long)
    cargo nextest run --locked --cargo-profile ci -p mech-sim --no-fail-fast -E "$filter" "${programs[@]/#/--test=}"
    ;;
  *)
    echo "usage: $0 short | long [part]" >&2
    exit 2
    ;;
esac
