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
# The branch's other arenas are timed after that, once each, to compare with its first one. Then come a battle, for a
# minute, because it takes that long to get going, a duel with two beam cannons, one with two blades, one with finishing cuts, one
# that shoots buildings down, one with cloaks and all else that mechs can wear, and the missions, once each.
# GPU_PROFILE_ARENAS="drum tether" times only those arenas next to the first.
#
# Then the branch profiles itself (`--profile`): what a frame's time goes on in a few heavy moments. It does so in its
# first arena, in the two others with the slowest frames (a mission counts as one), and in a battle, because all of them
# would take the better part of an hour.
# GPU_PROFILE_IN="drum landfall" picks others. Its tables go under the comparison.
#
# GPU_PROFILE_WHAT=mechs times mechs instead of arenas: a duel of each ready-made and each signature mech with itself, each ace
# in the last of their three mechs, battles that an ace turns up in, and ten at once of each enemy that nobody pilots. It times
# the missions named in GPU_PROFILE_ARENAS as well. Then it profiles the slowest of the duels and crowds, and a battle.
#
# GPU_PROFILE_WHAT=effects times the effects that change the whole picture, each alone and all together, next
# to none of them, in the colony and in a battle. Then it profiles both with all of them on, and takes pictures without and with.
#
# GPU_PROFILE_WHAT=missions times every mission for two and a half minutes, every arena, a battle, and a battle in which mechs
# lose arms, once each. Then it profiles the two slowest missions. It takes no pictures.
#
# GPU_PROFILE_WHAT=graphics times what the settings offer, from low to best, in the colony and in a battle.
#
# GPU_PROFILE_WHAT=battles times main and the branch in turns in what costs the most: a battle, and Freefall with its base full
# of enemies. For a change that is meant to make them cheaper. GPU_PROFILE_ARENAS names other places for the two to take turns in:
# arenas, missions, battle-<arena> for a battle there, and goals for one over relays and siege guns, which takes longer, since the
# first gun comes after a minute or two (a main that doesn't know them yet plays a plain one for as long). The branch then profiles itself in each of those,
# and with a number after it, as in whiteout+2900, in moments that many ticks later as well.
#
# GPU_PROFILE_WHAT=background times arenas and missions with and without what goes on far from the fight, in turns: the
# ones in GPU_PROFILE_ARENAS, or else the speeding starship.
#
# With every arena that comes to about 50 minutes, and the workflow gives up after 60: whoever adds a run here has to
# look at both.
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

shrink_pictures() {
  if ! command -v ffmpeg > /dev/null; then return; fi
  for picture in "$out"/pictures/*/*.png; do
    [ -f "$picture" ] || continue
    ffmpeg -loglevel error -y -i "$picture" -q:v 3 "${picture%.png}.jpg" < /dev/null && rm "$picture"
  done
}

for round in 1 2; do
  for build in "${builds[@]}"; do
    echo "Round $round: $build"
    folder="$out/$build-$round"
    # The "run" line is the last thing written, so with it nothing is missing, even if the
    # graphics driver then crashes the game as it exits (Calculus Belli's does on the T4).
    if ! play "$build" "$folder" --no-vsync --autotest "$seconds"; then
      if ! grep -q '^[0-9]*,[^,]*,run,' "$folder/logs/frame-times.csv" 2> /dev/null; then
        tail -40 "$folder/log.txt"
        # How far it came tells a crash in the fight from one while it loaded.
        tail -3 "$folder/logs/frame-times.csv" || true
        exit 1
      fi
      echo "::warning::The game failed as it exited, after its last time was taken. The times are complete."
    fi
  done
done
if [[ "${GPU_PROFILE_WHAT:-arenas}" == mechs ]]; then
  usage=$("$(realpath "$branch")" --help 2>&1 || true)
  aces=$(grep -oE -- '--ace [a-z|]+' <<< "$usage" | cut -d' ' -f2 | tr '|' '\n')
  kinds=$(grep -oE -- '--enemies [a-z|]+\[' <<< "$usage" | tr -d '[' | cut -d' ' -f2 | tr '|' '\n' || true)
  # What comes after "arena-" in the name of a run's folder, and the options it is played with.
  declare -A how=([nerve]="--nerve" [battle]="--nerve --battle")
  duels=()
  ready="seawall groundswell carapace skipjack cloudburst crosscurrent marlin"
  for mech in $ready ammonite hermit thumbsplitter man_o_war fiddler wrecklight; do
    how[$mech]="--nerve --mech $mech --rival $mech"
    duels+=("$mech")
  done
  for ace in $aces; do
    how[$ace]="--nerve --ace $ace --beaten 2"
    duels+=("$ace")
  done
  # An ace turns up half a minute into a battle.
  for ace in hush patience; do how[battle-$ace]="--nerve --battle --ace $ace --beaten 2"; done
  crowds=()
  for kind in $kinds; do
    how[ten-$kind]="--nerve --battle-of 1x10 --enemies $kind"
    crowds+=("ten-$kind")
  done
  # Missions that somebody asked for.
  for mission in ${GPU_PROFILE_ARENAS:-}; do how[$mission]="--nerve --mission $mission"; done
  for name in nerve "${duels[@]}" battle battle-hush battle-patience "${crowds[@]}" ${GPU_PROFILE_ARENAS:-}; do
    length="$seconds"
    [[ "$name" == battle* ]] && length=75
    [[ " ${GPU_PROFILE_ARENAS:-} " == *" $name "* ]] && length=150
    echo "Branch, $name: ${how[$name]}"
    # shellcheck disable=SC2086 # These are several options.
    play branch "$out/arena-$name-1" --no-vsync --autotest "$length" ${how[$name]} \
      || echo "::warning::The run ended with a failure; see arena-$name-1/log.txt."
  done
  python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"
  slowest=$(for name in "${duels[@]}" "${crowds[@]}"; do
    awk -F, -v name="$name" '$3 == "run" { p99 = $8 } END { if (p99) print p99, name }' \
      "$out/arena-$name-1/logs/frame-times.csv" 2> /dev/null || true
  done | sort -rn | head -1 | cut -d' ' -f2)
  for name in $slowest battle; do
    echo "Profile of $name"
    mkdir -p "$out/profile-$name/pictures"
    # shellcheck disable=SC2086
    play branch "$out/profile-$name" --profile --shots pictures ${how[$name]} || true
    { echo; echo "$name"; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$out/profile-$name/log.txt"; echo '```'; } >> "$out/summary.md"
  done
  for name in $ready "${crowds[@]}"; do
    mkdir -p "$out/pictures/$name"
    # shellcheck disable=SC2086
    play branch "$out/$name-pictures" --autotest 12 --every 90 --shots "$out/pictures/$name" ${how[$name]} || true
  done
  shrink_pictures
  exit
fi
if [[ "${GPU_PROFILE_WHAT:-arenas}" == battles ]]; then
  missions=$("$(realpath "$branch")" --help 2>&1 | grep -oE -- '--mission [a-z|-]+' | head -1 | cut -d' ' -f2 | tr '|' ' ' || true)
  declare -A how=([battle]="--battle --autotest 60" [goals]="--battle --goals --autotest 150")
  for mission in $missions; do how[$mission]="--mission $mission --autotest 100"; done
  main_usage=$("$(realpath "$main")" --help 2>&1 || true)
  places=""
  for name in ${GPU_PROFILE_ARENAS:-battle freefall}; do [[ "$name" == *+* ]] || places="$places $name"; done
  for name in $places; do
    if [[ "$name" == battle-* ]]; then how[$name]="--battle --arena ${name#battle-} --autotest 60"; fi
    how[$name]="${how[$name]:---arena $name --autotest $seconds}"
  done
  for round in 1 2; do
    for name in $places; do
      for build in "${builds[@]}"; do
        # Main can't play a mission that comes with this branch.
        if [[ "$build" == main && " $missions " == *" $name "* && ! "$main_usage" =~ --mission\ [a-z|-]*$name ]]; then continue; fi
        echo "Round $round: $name, $build"
        options="${how[$name]}"
        if [[ "$build" == main && "$main_usage" != *--goals* ]]; then options="${options/--goals /}"; fi
        # shellcheck disable=SC2086 # These are several options.
        play "$build" "$out/arena-$name-$build-$round" --no-vsync $options || echo "::warning::The run ended with a failure."
      done
    done
  done
  python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  for name in ${GPU_PROFILE_ARENAS:-}; do
    echo "Profile of $name"
    mkdir -p "$out/profile-$name/pictures"
    what="${how[${name%+*}]}"
    later=0
    if [[ "$name" == *+* ]]; then later="${name#*+}"; fi
    # shellcheck disable=SC2086
    play branch "$out/profile-$name" --profile --later "$later" --shots pictures ${what%--autotest*} || true
    { echo; echo "$name"; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$out/profile-$name/log.txt"; echo '```'; } >> "$out/summary.md"
  done
  shrink_pictures
  exit
fi
if [[ "${GPU_PROFILE_WHAT:-arenas}" == missions ]]; then
  usage=$("$(realpath "$branch")" --help 2>&1 || true)
  missions=$(grep -oE -- '--mission [a-z|-]+' <<< "$usage" | head -1 | cut -d' ' -f2 | tr '|' '\n')
  arenas=$(grep -oE -- '--arena [a-z|-]+' <<< "$usage" | head -1 | cut -d' ' -f2 | tr '|' '\n' | tail -n +2)
  declare -A how=([battle]="--battle --autotest 60" [battle-limbs]="--battle --limbs --autotest 60")
  for mission in $missions; do how[$mission]="--mission $mission --autotest 150"; done
  for arena in ${GPU_PROFILE_ARENAS:-$arenas}; do how[$arena]="--arena $arena --autotest $seconds"; done
  for name in battle battle-limbs $missions ${GPU_PROFILE_ARENAS:-$arenas}; do
    echo "Branch, $name: ${how[$name]}"
    # shellcheck disable=SC2086 # These are several options.
    play branch "$out/arena-$name-1" --no-vsync ${how[$name]} || echo "::warning::The run ended with a failure; see arena-$name-1/log.txt."
    # So that the numbers are there even if the workflow runs out of time.
    python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  done
  slowest=$(for mission in $missions; do
    awk -F, -v name="$mission" '$3 == "run" { p99 = $8 } END { if (p99) print p99, name }' \
      "$out/arena-$mission-1/logs/frame-times.csv" 2> /dev/null || true
  done | sort -rn | head -2 | cut -d' ' -f2)
  for mission in $slowest; do
    echo "Profile of $mission"
    mkdir -p "$out/profile-$mission/pictures"
    play branch "$out/profile-$mission" --profile --shots pictures --mission "$mission" || true
    { echo; echo "$mission"; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$out/profile-$mission/log.txt"; echo '```'; } >> "$out/summary.md"
  done
  shrink_pictures
  exit
fi
if [[ "${GPU_PROFILE_WHAT:-arenas}" == effects ]]; then
  effects="blast_light light_rays bent_air speed_blur"
  all=""
  none=""
  for effect in $effects; do
    all="$all --set $effect=1"
    none="$none --set $effect=0"
  done
  for round in 1 2; do
    for name in none $effects all; do
      how="$none --set $name=1"
      if [[ "$name" == none ]]; then how="$none"; elif [[ "$name" == all ]]; then how="$all"; fi
      echo "Round $round: branch, $name"
      # shellcheck disable=SC2086 # These are several options.
      play branch "$out/arena-$name-$round" --no-vsync --autotest "$seconds" $how || echo "::warning::The run ended with a failure; see arena-$name-$round/log.txt."
    done
    # shellcheck disable=SC2086
    for name in none all; do
      how="$none"
      if [[ "$name" == all ]]; then how="$all"; fi
      echo "Round $round: branch, a battle with $name"
      play branch "$out/arena-battle-$name-$round" --no-vsync --autotest 60 --battle $how || echo "::warning::The battle ended with a failure."
      play branch "$out/arena-aftershock-$name-$round" --no-vsync --autotest 60 --mission aftershock $how || echo "::warning::The mission ended with a failure."
    done
  done
  python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"
  for what in "" --battle; do
    folder="$out/profile$what"
    mkdir -p "$folder/pictures"
    # shellcheck disable=SC2086
    play branch "$folder" --profile --shots pictures $what $all || true
    { echo; echo "with all effects${what:+, in a battle}"; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$folder/log.txt"; echo '```'; } >> "$out/summary.md"
  done
  for name in none $effects all; do
    how="$none --set $name=1"
    if [[ "$name" == none ]]; then how="$none"; elif [[ "$name" == all ]]; then how="$all"; fi
    mkdir -p "$out/pictures/$name"
    # shellcheck disable=SC2086
    play branch "$out/$name-pictures" --autotest 30 --every 15 --from 60 --shots "$out/pictures/$name" $how || true
  done
  shrink_pictures
  exit
fi
if [[ "${GPU_PROFILE_WHAT:-arenas}" == graphics ]]; then
  for round in 1 2; do
    for preset in low medium high best; do
      echo "Round $round: branch, graphics on $preset"
      play branch "$out/arena-$preset-$round" --no-vsync --autotest "$seconds" --graphics "$preset" || echo "::warning::The run ended with a failure; see arena-$preset-$round/log.txt."
      play branch "$out/arena-battle-$preset-$round" --no-vsync --autotest 60 --battle --graphics "$preset" || echo "::warning::The battle ended with a failure."
    done
  done
  python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"
  for preset in low medium high best; do
    mkdir -p "$out/pictures/$preset"
    play branch "$out/$preset-pictures" --autotest 12 --every 60 --from 60 --shots "$out/pictures/$preset" --graphics "$preset" || true
  done
  shrink_pictures
  exit
fi
if [[ "${GPU_PROFILE_WHAT:-arenas}" == background ]]; then
  places="${GPU_PROFILE_ARENAS:-headlong}"
  missions=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -- '--mission [a-z|]+' | cut -d' ' -f2 | tr '|' ' ' || true)
  for round in 1 2 3; do
    for place in $places; do
      how="--arena $place"
      if [[ " $missions " == *" $place "* ]]; then how="--mission $place"; fi
      for amount in 0 1; do
        echo "Round $round: branch, $place, background $amount"
        # shellcheck disable=SC2086 # These are several options.
        play branch "$out/arena-$place-background-$amount-$round" --no-vsync --autotest "$seconds" $how --set "background=$amount" \
          || echo "::warning::The run ended with a failure; see arena-$place-background-$amount-$round/log.txt."
      done
    done
  done
  python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
  grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"
  for place in $places; do
    how="--arena $place"
    if [[ " $missions " == *" $place "* ]]; then how="--mission $place"; fi
    mkdir -p "$out/pictures/$place"
    # shellcheck disable=SC2086
    play branch "$out/$place-pictures" --autotest 30 --shots "$out/pictures/$place" $how || true
  done
  shrink_pictures
  exit
fi
# Every arena after the first, which is the one timed above, or only those asked for.
arenas=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -- '--arena [a-z|-]+' | cut -d' ' -f2 | tr '|' '\n' | tail -n +2 || true)
arenas="${GPU_PROFILE_ARENAS:-$arenas}"
for arena in $arenas; do
  echo "Branch, $arena"
  folder="$out/arena-$arena-1"
  if ! play branch "$folder" --no-vsync --autotest "$seconds" --arena "$arena"; then
    echo "::warning::The run in $arena ended with a failure; see $(basename "$folder")/log.txt."
  fi
done
battle=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -m1 -- '--battle\b' | head -1 || true)
if [ -n "$battle" ]; then
  echo "Branch, a battle"
  play branch "$out/arena-battle-1" --no-vsync --autotest 60 --battle || echo "::warning::The battle ended with a failure; see arena-battle-1/log.txt."
fi
# Two beam cannons, because no other weapon covers as much of the picture.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--rival* ]]; then
  echo "Branch, two beam cannons"
  play branch "$out/arena-beams-1" --no-vsync --autotest "$seconds" --mech lamplighter --rival lamplighter \
    || echo "::warning::The duel with beams ended with a failure; see arena-beams-1/log.txt."
fi
# Two blades that hardly ever let go of each other: their light, their trails and their sparks lie over one another.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--blades* ]]; then
  echo "Branch, two blades"
  play branch "$out/arena-blades-1" --no-vsync --autotest "$seconds" --blades \
    || echo "::warning::The duel with blades ended with a failure; see arena-blades-1/log.txt."
fi
# Three finishing cuts, at ticks 2181, 3090 and 4143 when this was written: a mech is cut up while the camera is close by.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--finishes* ]]; then
  echo "Branch, finishing cuts"
  play branch "$out/arena-finishes-1" --no-vsync --autotest 74 --blades --finishes --arena frozen-sea \
    || echo "::warning::The duel with finishing cuts ended with a failure; see arena-finishes-1/log.txt."
fi
# Buildings shot to pieces one after another: holes are cut into their models, and what loses its support falls in dust.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--breaks* ]]; then
  echo "Branch, falling buildings"
  play branch "$out/arena-breaks-1" --no-vsync --autotest 60 --breaks \
    || echo "::warning::The run with falling buildings ended with a failure; see arena-breaks-1/log.txt."
fi
# Mechs that grab each other, and drag each other through containers and buildings, and towers that come down on them.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--grab* ]]; then
  topples=()
  if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--topples* ]]; then topples=(--topples); fi
  echo "Branch, grabs and falling towers"
  play branch "$out/arena-grab-1" --no-vsync --autotest 115 --grab "${topples[@]}" --level easy \
    || echo "::warning::The run in which mechs grab each other ended with a failure; see arena-grab-1/log.txt."
fi
# Masts and containers cut down with the blade one after another.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--hews* ]]; then
  echo "Branch, scenery cut with the blade"
  play branch "$out/arena-hews-1" --no-vsync --autotest 20 --hews \
    || echo "::warning::The run in which a blade cuts scenery ended with a failure; see arena-hews-1/log.txt."
fi
# A signature mech has models of its own, and the widest beam.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--rival* ]]; then
  echo "Branch, two Ammonites"
  play branch "$out/arena-ammonites-1" --no-vsync --autotest "$seconds" --mech ammonite --rival ammonite \
    || echo "::warning::The duel of Ammonites ended with a failure; see arena-ammonites-1/log.txt."
fi
# Everything that a mech can wear, on both. It changes nothing about the fight, so what these take longer than the
# branch's first runs is what it costs.
if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--rival* ]]; then
  dressed="$out/dressed.toml"
  cat > "$dressed" << 'END'
[extras]
crest = "quills"
antennas = "both"
plates = "slabs"
cables = "torn"
fins = "blades"
skirts = "both"
cloak = "full"
END
  for round in 1 2; do
    echo "Round $round: branch, two mechs with everything on"
    play branch "$out/arena-dressed-$round" --no-vsync --autotest "$seconds" --mech "$dressed" --rival "$dressed" \
      || echo "::warning::The dressed duel ended with a failure; see arena-dressed-$round/log.txt."
  done
fi
# A mission is long enough for the way in and a good part of what comes after, and the falling ship for all of it:
# its last blast is the largest there is.
missions=$( ("$(realpath "$branch")" --help 2>&1 || true) | grep -oE -- '--mission [a-z|-]+' | cut -d' ' -f2 | tr '|' '\n' || true)
# The rocket takes longer to get to its blast.
for mission in $missions; do
  echo "Branch, the mission $mission"
  length=118
  if [[ "$mission" == liftoff ]]; then length=181; fi
  # And the last stand to its lift.
  if [[ "$mission" == rearguard ]]; then length=165; fi
  play branch "$out/arena-$mission-1" --no-vsync --autotest "$length" --mission "$mission" \
    || echo "::warning::The mission ended with a failure; see arena-$mission-1/log.txt."
done
python3 "$here/gpu_compare.py" "$out" > "$out/summary.md"
grep -m1 -o 'AdapterInfo.*' "$out/branch-1/log.txt"

if [[ "$("$(realpath "$branch")" --help 2>&1 || true)" == *--profile* ]]; then
  # By the time that one frame in a hundred is over, as the run's own line has it.
  slowest=$(for arena in $arenas $missions; do
    awk -F, -v arena="$arena" '$3 == "run" { p99 = $8 } END { if (p99) print p99, arena }' \
      "$out/arena-$arena-1/logs/frame-times.csv" 2> /dev/null || true
  done | sort -rn | head -2 | cut -d' ' -f2)
  for what in "" ${GPU_PROFILE_IN:-$slowest ${battle:+battle}}; do
    echo "Profile ${what:+of $what}"
    folder="$out/profile${what:+-$what}"
    how=(${what:+--arena "$what"})
    if [[ "$what" == battle ]]; then how=(--battle); fi
    if [[ -n "$what" && " ${missions//$'\n'/ } " == *" $what "* ]]; then how=(--mission "$what"); fi
    mkdir -p "$folder/pictures"
    play branch "$folder" --profile --shots pictures "${how[@]}" || true
    if ! grep -q '^==== end' "$folder/log.txt"; then echo "::warning::The profile in $folder is not complete."; tail -20 "$folder/log.txt"; fi
    { echo; echo '```'; sed -n '/^==== profile/,/^==== end/p' "$folder/log.txt"; echo '```'; } >> "$out/summary.md"
  done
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
for mission in $missions; do
  mkdir -p "$out/pictures/$mission"
  play branch "$out/$mission-pictures" --autotest 60 --shots "$out/pictures/$mission" --mission "$mission" || true
done
shrink_pictures
