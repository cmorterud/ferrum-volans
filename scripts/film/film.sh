#!/usr/bin/env bash
# Films the plans beside it on the rented card: film.sh <the game> <out dir> <size> [plan...]
# Each plan's first line is "#args ...", which the game is started with. Never for main.
set -uo pipefail
program=$(realpath "$1"); out="$2"; size="$3"; shift 3
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"; out=$(cd "$out" && pwd)
chmod +x "$program" "$(dirname "$program")/ffmpeg"
export LD_LIBRARY_PATH="$(dirname "$program")${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export REEL_FFMPEG="$(dirname "$program")/ffmpeg"
export REEL_CODEC="-vf scale=1920:1080:flags=lanczos:out_color_matrix=bt709:out_range=tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -preset veryfast -crf 11 -g 15 -pix_fmt yuv420p"
plans=("$@")
[ ${#plans[@]} -gt 0 ] || plans=($(cd "$here/plans" && ls *.toml | sed 's/\.toml$//'))
for plan in "${plans[@]}"; do
  start=$(date +%s)
  args=$(sed -n 's/^#args //p' "$here/plans/$plan.toml")
  mkdir -p "$out/$plan" "/tmp/film/$plan"
  # shellcheck disable=SC2086
  (cd "/tmp/film/$plan" && REEL="$here/plans/$plan.toml" RUST_LOG=info timeout 900 "$program" --no-window "$size" --graphics best \
    --autotest 400 --shots "$out/$plan" --only-shots --sound --set music_volume=0 $args > "$out/$plan/log.txt" 2>&1)
  echo "$plan: exit $?, $(( $(date +%s) - start )) s: $(ls -s --block-size=M "$out/$plan" | tr '\n' ' ')"
  "$(dirname "$program")/ffmpeg" -v error -y -f s16le -ar 48000 -ac 2 -i "$out/$plan/sound.pcm" "$out/$plan/sound.flac" < /dev/null && rm "$out/$plan/sound.pcm"
done
