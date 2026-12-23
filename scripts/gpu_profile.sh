#!/usr/bin/env bash
# Times the game's scripted run with two builds on this machine's graphics card, with no window,
# takes pictures, and writes a table that compares the two (scripts/gpu_compare.py):
#
#     scripts/gpu_profile.sh <main's program> <the branch's program> <out dir> [seconds]
#
# The GPU profile workflow runs it on the rented T4 (tools/gpu-runner/README.md). The two builds
# take turns, twice each, so that a machine that slows down or speeds up as it warms does so for
# both, and the table can say how much one build differs from itself.
#
# The branch's other arenas are timed after that, twice each, to compare with its first one. Then come a battle, for a
# minute, because it takes that long to get going, and a duel with two beam cannons.
# GPU_PROFILE_ARENAS="drum tether" times only those arenas next to the first.
#
# Then the branch profiles itself in each arena (`--profile`): what a frame's time goes on in a few heavy moments,
# at 1920x1080 and at a MacBook's screen size. Its tables go under the comparison.
#
# It needs a build that can draw with no window (`--no-window <width>x<height>`), and reads the
# "run" line that `--autotest` adds to logs/frame-times.csv.
set -euo pipefail
main="$1"
branch="$2"
out="$3"
seconds="${4:-30}"
size="${GPU_PROFILE_SIZE:-1920x1080}"
here=$(cd "$(dirname "$0")" && pwd)
if ! [[ "$seconds" =~ ^[0-9]{2,3}$ ]] || [ "$((10#$seconds))" -lt 15 ] || [ "$((10#$seconds))" -gt 120 ]; then
  echo "::error::Seconds must be a whole number from 15 to 120, not: $seconds"
  exit 1
fi
mkdir -p "$out"
out=$(cd "$out" && pwd)

for program in "$main" "$branch"; do
  if ! [ -f "$program" ]; then echo "::error::There is no game at $program."; exit 1; fi
  chmod +x "$program"
done

# The build brings the sound library along, for a machine that lacks it.
LD_LIBRARY_PATH="$(dirname "$(realpath "$branch")")${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LD_LIBRARY_PATH

# Taken in full first: the game answers --help with its usage and a failure, which a pipe would report.
can_draw_without_a_window() {
  local usage
  usage=$("$1" --help 2>&1 || true)
  [[ "$usage" == *--no-window* ]] || { echo "$1 --help says: $usage"; return 1; }
}
if ! can_draw_without_a_window "$branch"; then
  echo "::error::This branch's game does not offer --no-window, or does not start here, so it cannot be timed."
  exit 1
fi
builds=(branch)
if can_draw_without_a_window "$main"; then
  builds=(main branch)
else
  echo "::warning::Main's game does not offer --no-window, so only the branch is timed."
fi

# Runs one build in a folder of its own, where it leaves logs/ and its output, log.txt.
play() { # <build> <folder> <option>...
  local program folder="$2" status=0 adapter
  program=$(realpath "${!1}")
  shift 2
  mkdir -p "$folder"
  (cd "$folder" && RUST_LOG=info timeout 300 "$program" --no-window "$size" "$@" > log.txt 2>&1) || status=$?
  # Drawing in software would time the processor, and pass for a very slow card.
  adapter=$(grep -m1 "AdapterInfo" "$folder/log.txt" || true)
  if ! [[ "$adapter" =~ device_type:\ [A-Za-z]*Gpu ]]; then
    tail -40 "$folder/log.txt"
    echo "::error::It did not draw on a graphics card, or did not say what it drew on."
    exit 1
  fi
  return "$status"
}

for round in 1 2; do
  for build in "${builds[@]}"; do
    echo "Round $round: $build"
    folder="$out/$build-$round"
    # The "run" line is the last thing written, so with it nothing is missing, even if the
    # graphics driver then crashes the game as it exits (Calculus Belli's does on the T4).
    if ! play "$build" "$folder" --no-vsync --autotest "$seconds"; then
      if ! grep -q '^[0-9]*,[^,]*,run,' "$folder/logs/frame-times.csv" 2> /dev/null; then tail -40 "$folder/log.txt"; exit 1; fi
      echo "::warning::The game failed as it exited, after its last time was taken. The times are complete."
    fi
  done
done
# Every arena after the first, which is the one timed above, or only those asked for.
arenas=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -- '--arena [a-z|-]+' | cut -d' ' -f2 | tr '|' '\n' | tail -n +2 || true)
arenas="${GPU_PROFILE_ARENAS:-$arenas}"
for arena in $arenas; do
  for round in 1 2; do
    echo "Round $round: branch, $arena"
    folder="$out/arena-$arena-$round"
    if ! play branch "$folder" --no-vsync --autotest "$seconds" --arena "$arena"; then
      echo "::warning::The run in $arena ended with a failure; see $(basename "$folder")/log.txt."
    fi
  done
done
battle=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -m1 -- '--battle\b' | head -1 || true)
if [ -n "$battle" ]; then
  for round in 1 2; do
    echo "Round $round: branch, a battle"
    play branch "$out/arena-battle-$round" --no-vsync --autotest 60 --battle || echo "::warning::The battle ended with a failure; see arena-battle-$round/log.txt."
  done
fi
# Two beam cannons, because no other weapon covers as much of the picture.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--rival* ]]; then
  for round in 1 2; do
    echo "Round $round: branch, two beam cannons"
    play branch "$out/arena-beams-$round" --no-vsync --autotest "$seconds" --mech lamplighter --rival lamplighter \
      || echo "::warning::The duel with beams ended with a failure; see arena-beams-$round/log.txt."
  done
fi
python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"

if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--profile* ]]; then
  for size in 1920x1080 3024x1890; do
    for arena in "" $arenas; do
      # The 3D picture is no larger there, so once is enough for the others.
      if [[ -n "$arena" && "$size" != 1920x1080 ]]; then continue; fi
      echo "Profile at $size ${arena:+in $arena}"
      folder="$out/profile-$size${arena:+-$arena}"
      mkdir -p "$folder/pictures"
      play branch "$folder" --profile --shots pictures ${arena:+--arena "$arena"} || true
      if ! grep -q '^==== end' "$folder/log.txt"; then echo "::warning::The profile in $folder is not complete."; tail -20 "$folder/log.txt"; fi
      { echo; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$folder/log.txt"; echo '```'; } >> "$out/summary.md"
    done
  done
  size="${GPU_PROFILE_SIZE:-1920x1080}"
fi

# Pictures last and apart: taking one holds up the frame it is of. They step one tick a frame, so
# both builds show the same moments. The times above stand without them.
for build in "${builds[@]}"; do
  pictures="$out/pictures/$build"
  mkdir -p "$pictures"
  play "$build" "$out/$build-pictures" --autotest 15 --shots "$pictures" || true
  if ! compgen -G "$pictures/*.png" > /dev/null; then echo "::warning::No pictures of $build; see $build-pictures/log.txt."; fi
done
for arena in $arenas; do
  mkdir -p "$out/pictures/$arena"
  play branch "$out/$arena-pictures" --autotest 15 --shots "$out/pictures/$arena" --arena "$arena" || true
done
if [ -n "$battle" ]; then
  mkdir -p "$out/pictures/battle"
  play branch "$out/battle-pictures" --autotest 45 --shots "$out/pictures/battle" --battle || true
fi
if command -v ffmpeg > /dev/null; then
  for picture in "$out"/pictures/*/*.png; do
    [ -f "$picture" ] || continue
    ffmpeg -loglevel error -y -i "$picture" -q:v 3 "${picture%.png}.jpg" < /dev/null && rm "$picture"
  done
fi
