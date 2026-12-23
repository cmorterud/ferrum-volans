#!/usr/bin/env bash
# Not to be merged: starts missions on GitHub's Mac, in a window as a player does, and says whether its picture moves.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
sysctl hw.memsize hw.ncpu; sw_vers
cat > see.py <<'P'
import struct, subprocess, sys
def look(name):
    subprocess.run(["sips", "-s", "format", "bmp", "-Z", "320", name, "--out", "now.bmp"], capture_output=True)
    raw = open("now.bmp", "rb").read()
    start, wide, high, bits = struct.unpack_from("<I", raw, 10)[0], *struct.unpack_from("<ii", raw, 18), struct.unpack_from("<H", raw, 28)[0]
    step, high = bits // 8, abs(high)
    row = (wide * step + 3) // 4 * 4
    return [raw[start + y * row + x * step + 1] for y in range(0, high, 2) for x in range(0, wide, 2)]
before = None
for name in sys.argv[1:]:
    try: now = look(name)
    except Exception as why: print(name, why); continue
    moved = sum(abs(a - b) for a, b in zip(before, now)) / len(now) if before else -1
    print(f"{name}: brightness {sum(now) / len(now):.1f}, changed by {moved:.2f}")
    before = now
P
export RUST_LOG=info,wgpu=warn RUST_BACKTRACE=1
play() { # name, seconds, mission, settings
  local name=$1 long=$2 mission=$3; shift 3
  env "$@" "$program" --mission "$mission" > "$name.txt" 2>&1 &
  local game=$!
  for shot in $(seq -w 1 $((long / 6))); do
    sleep 6
    screencapture -x -t jpg "$name-$shot.jpg" || true
    kill -0 "$game" 2> /dev/null || { echo "$name: gone after $shot"; break; }
  done
  kill "$game" 2> /dev/null; wait "$game"; echo "=== $name: exit $?"
  python3 see.py "$name"-*.jpg
  grep -v 'un-applied' "$name.txt" | cut -c1-3000 | head -30
  echo ...; grep -v 'un-applied' "$name.txt" | cut -c1-3000 | tail -25
  echo "gave up: $(grep -c 'gave up' "$name.txt")"
}
play plain 110 flashover A=1
play checked 170 flashover MTL_DEBUG_LAYER=1 MTL_DEBUG_LAYER_ERROR_MODE=nslog MTL_DEBUG_LAYER_WARNING_MODE=nslog
play shaders 420 flashover MTL_SHADER_VALIDATION=1 MTL_SHADER_VALIDATION_FAIL_MODE=zerofill
exit 0
