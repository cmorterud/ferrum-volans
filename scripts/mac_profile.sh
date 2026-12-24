#!/usr/bin/env bash
# Profiles a build on this Mac's graphics with no window, in a duel and in a battle, and prints the tables:
#
#     scripts/mac_profile.sh <program> <out dir>
#
# The profile's screen is a MacBook's in size, because what goes over all of it costs time there. The fight
# itself is drawn no larger than 1920x1200 on any screen.
#
# The Mac profile workflow runs it on GitHub's Mac. It works on any other just as well.
set -euo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2/pictures" "$2/pictures--battle"
cd "$2"

for fight in "" --battle; do
  log="profile$fight.txt"
  # shellcheck disable=SC2086 # No option at all is meant when it is empty.
  RUST_LOG=info "$program" --profile --no-window 3200x1800 --shots "pictures$fight" $fight > "$log" 2>&1 || true
  grep -m1 -o 'AdapterInfo.*' "$log" || true
  if ! grep -q '^==== end' "$log"; then
    grep -v 'un-applied commands' "$log" | tail -40
    echo "::error::The profile is not complete."
    exit 1
  fi
  sed -n '/^==== profile/,/^==== end/p' "$log"
done

# The same fight with the picture always whole, and shrinking while frames run late as it does in play.
# The mission goes through the fortress's gate, behind which much shows up for the first time. In the one before it
# buildings are shot to pieces and fall.
for way in "" --keep-up --battle "--battle --keep-up" --breaks "--mission landfall"; do
  log="fight${way// /}.txt"
  seconds=30
  [[ "$way" == *mission* || "$way" == --breaks ]] && seconds=60
  # shellcheck disable=SC2086 # No option at all is meant when it is empty.
  RUST_LOG=info "$program" --no-window 1920x1200 --no-vsync --autotest "$seconds" $way > "$log" 2>&1 || true
  echo "${way:-always whole}: $(grep -m1 '^autotest: .* frames' "$log" || tail -5 "$log")"
  grep -o 'the 3D picture is drawn.*' "$log" | sort | uniq -c || true
  # Whatever is only prepared then is missing for a moment.
  grep -o 'ready to draw after.*\|a frame took.*\|prepared in the middle of a game.*' "$log" | cut -c 1-160 || true
done
