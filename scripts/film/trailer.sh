#!/usr/bin/env bash
# Makes the whole trailer from the game: scripts/film/trailer.sh [work dir, default target/trailer]
# Needs cargo, ffmpeg (with libx264), python3, a graphics card and about 15 GB of disk. It films every scene the cut uses,
# renders the music, joins them. What is already there is kept, so it can be stopped and started again;
# delete film/<scene> in the work dir to film that one again. SIZE=1920x1080 films faster and less finely.
#
# The scenes are moments of scripted runs, picked by tick, and a change to the simulation can move them. So this builds the
# game as it was when the trailer was cut. GAME=here films with the game of this checkout: look at every scene then, and
# move the ticks in trailer.py and the plans where something happens at another time now.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(cd "$here/../.." && pwd)
work=${1:-$repo/target/trailer}; mkdir -p "$work/film"; work=$(cd "$work" && pwd)
size=${SIZE:-2560x1440}; list="$here/trailer.py"
for tool in cargo ffmpeg python3; do command -v $tool > /dev/null || { echo "$tool is missing"; exit 1; }; done
ffmpeg -hide_banner -encoders 2> /dev/null | grep libx264 > /dev/null || { echo "this ffmpeg has no libx264"; exit 1; }
python=python3
if ! python3 -c 'import numpy, PIL' 2> /dev/null; then
  python="$work/python/bin/python"
  "$python" -c 'import numpy, PIL' 2> /dev/null || { python3 -m venv "$work/python"; "$python" -m pip install -q numpy pillow; }
fi

# The last commit of pull request 211, which GitHub keeps.
filmed=18d1b5356e2c67703eb955710ca72a406b997218
game=$repo
if [ "${GAME:-}" != here ]; then
  game="$work/game"
  if [ ! -e "$game/Cargo.toml" ]; then
    git -C "$repo" cat-file -e "$filmed^{commit}" 2> /dev/null || git -C "$repo" fetch origin refs/pull/211/head
    git -C "$repo" worktree prune
    git -C "$repo" worktree add --detach "$game" "$filmed"
  fi
fi

echo "1 of 4: building the game"
cd "$game"
cargo build --locked --release -p mech-app
cargo build --locked --release -p mech-sound --example trailer
built=${CARGO_TARGET_DIR:-$game/target}/release

echo "2 of 4: the music"
"$built/examples/trailer" "$work/music" "$here/music.txt"

export REEL_CODEC="-vf scale=1920:1080:flags=lanczos:out_color_matrix=bt709:out_range=tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -preset veryfast -crf 11 -g 15 -pix_fmt yuv420p"
plans=$(TRAILER_WORK="$work" "$python" "$list" plans)
count=$(echo "$plans" | wc -w | tr -d ' '); n=0
echo "3 of 4: filming $count scenes at $size"
for plan in $plans; do
  n=$((n + 1)); out="$work/film/$plan"
  [ -e "$out/sound.flac" ] && { echo "  $n/$count $plan: already there"; continue; }
  rm -rf "$out"; mkdir -p "$out" "$work/run/$plan"; start=$(date +%s)
  args=$(sed -n 's/^#args //p' "$here/plans/$plan.toml")
  # shellcheck disable=SC2086
  (cd "$work/run/$plan" && REEL="$here/plans/$plan.toml" RUST_LOG=info "$built/mech-app" --no-window "$size" --graphics best \
    --autotest 400 --shots "$out" --only-shots --sound --set music_volume=0 $args < /dev/null > "$out/log.txt" 2>&1) \
    || { echo "  $plan failed, see $out/log.txt"; exit 1; }
  # Under another name until it is whole: its being there says that the scene is done.
  ffmpeg -v error -y -f s16le -ar 48000 -ac 2 -i "$out/sound.pcm" "$out/part.flac" < /dev/null
  mv "$out/part.flac" "$out/sound.flac"; rm "$out/sound.pcm"
  echo "  $n/$count $plan: $(($(date +%s) - start)) s"
done

echo "4 of 4: cutting it together"
TRAILER_WORK="$work" "$python" "$here/cut.py" "$list" "$work/ferrum-volans-trailer.mp4"
echo "Done: $work/ferrum-volans-trailer.mp4"
