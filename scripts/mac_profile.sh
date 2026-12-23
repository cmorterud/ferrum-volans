#!/usr/bin/env bash
# Profiles a build on this Mac's graphics with no window, and prints the tables:
#
#     scripts/mac_profile.sh <program> <out dir>
#
# The Mac profile workflow runs it on GitHub's Mac. It works on any other just as well.
set -euo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2/pictures"
cd "$2"

RUST_LOG=info "$program" --profile --no-window 1920x1200 --shots pictures > profile.txt 2>&1 || true
grep -m1 -o 'AdapterInfo.*' profile.txt || true
if ! grep -q '^==== end' profile.txt; then
  grep -v 'un-applied commands' profile.txt | tail -40
  echo "::error::The profile is not complete."
  exit 1
fi
sed -n '/^==== profile/,/^==== end/p' profile.txt

# The same fight with the picture always whole, and shrinking while frames run late as it does in play.
for way in "" --keep-up; do
  log="fight$way.txt"
  # shellcheck disable=SC2086 # No option at all is meant when it is empty.
  RUST_LOG=info "$program" --no-window 1920x1200 --no-vsync --autotest 30 $way > "$log" 2>&1 || true
  echo "${way:-always whole}: $(grep -m1 '^autotest: .* frames' "$log" || tail -5 "$log")"
  grep -o 'the 3D picture is drawn.*' "$log" | sort | uniq -c || true
done
