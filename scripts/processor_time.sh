#!/usr/bin/env bash
# What a frame costs the processor, on a Linux computer with no graphics card, for one build or for several that take turns:
#
#     scripts/processor_time.sh <program> [<program>...] -- <seconds> [option of the game]...
#     scripts/processor_time.sh main/mech-app target/release/mech-app -- 30 --mission landfall
#
# It draws nothing (scripts/no_draw/no_draw.c), so it says nothing about what costs the graphics card. Compare builds
# only with each other, on the same computer and while nothing else runs on it. A graphics card's own driver also takes
# time for each draw, which isn't in here: look at how many there are.
#
# It needs release builds, a C compiler and Mesa's drivers: apt-get install gcc mesa-vulkan-drivers libasound2t64. The builds
# of any "GPU profile" run on GitHub are kept for three days as gpu-main and gpu-branch, which saves building main.
#
# The frame times are those of the slower of the two that take turns, the game and the drawing. "All threads" adds up what every
# thread did for a frame, in ms, so it also shows what the other one of the two costs.
#
# ROUNDS=3 has each build play three times instead of twice. OUT=folder keeps the logs there.
set -euo pipefail
programs=()
while [ $# -gt 0 ] && [ "$1" != -- ]; do programs+=("$(realpath "$1")"); shift; done
if [ ${#programs[@]} = 0 ] || [ $# -lt 2 ]; then sed -n '2,6p' "$0"; exit 1; fi
seconds="$2"
shift 2
here=$(cd "$(dirname "$0")" && pwd)
out="${OUT:-$(mktemp -d)}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
cc -O2 -Wall -shared -fPIC -o "$out/libno_draw.so" "$here/no_draw/no_draw.c" -ldl
echo "{\"file_format_version\": \"1.0.1\", \"ICD\": {\"library_path\": \"$out/libno_draw.so\", \"api_version\": \"1.3.0\"}}" > "$out/no_draw.json"

printf '%-8s%-7s%8s%10s%10s%10s%14s%14s  %s\n' build round frames p50 p99 slowest "draws/frame" "all threads" "slowest near ticks"
for round in $(seq "${ROUNDS:-2}"); do
  for i in "${!programs[@]}"; do
    folder="$out/build$((i + 1))-$round"
    mkdir -p "$folder"
    # Hardly any pixels, as the driver still clears and copies them.
    (cd "$folder" && VK_DRIVER_FILES="$out/no_draw.json" RUST_LOG=info \
      LD_LIBRARY_PATH="$(dirname "${programs[$i]}")${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
      timeout $((seconds + 120)) "${programs[$i]}" --no-window 64x36 --no-vsync --autotest "$seconds" "$@" > log.txt 2>&1) || true
    sed -i 's/\x1b\[[0-9;]*m//g' "$folder/log.txt"
    run=$(grep ',run,' "$folder/logs/frame-times.csv" 2> /dev/null | tail -1 || true)
    if [ -z "$run" ]; then tail -20 "$folder/log.txt"; echo "Build $((i + 1)) did not get to the end."; exit 1; fi
    IFS=, read -r _ _ _ _ frames _ p50 p99 slowest _ <<< "$run"
    draws=$(sed -n 's/^no_draw: \([0-9]*\) draws/\1/p' "$folder/log.txt")
    near=$(grep -o 'slowest frames: .*' "$folder/log.txt" | grep -o 'tick [0-9]*' | cut -d' ' -f2 | tr '\n' ' ' || true)
    busy=$(sed -n 's/^autotest: \([0-9.]*\) ms of the processor.*/\1/p' "$folder/log.txt")
    printf '%-8s%-7s%8s%10s%10s%10s%14s%14s  %s\n' $((i + 1)) "$round" "$frames" "$p50" "$p99" "$slowest" \
      "${draws:+$((draws / frames))}" "${busy:--}" "$near"
  done
done
