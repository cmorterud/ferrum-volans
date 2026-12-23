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
play() { # name, mission, settings
  local name=$1 mission=$2; shift 2
  env "$@" "$program" --mission "$mission" --no-window 2024x1138 --autotest 6 > "$name.txt" 2>&1
  echo "=== $name: exit $?"
  grep 'ready to draw\|gave up\|ERROR' "$name.txt" | cut -c1-400 | head -8
  local ready; ready=$(grep -n 'ready to draw' "$name.txt" | cut -d: -f1)
  echo "slow while loading, by step: times, worst, sum in ms"
  head -"${ready:-9999}" "$name.txt" | sed -n 's/.*SLOW Some("\(.*\)") \([0-9]*\) ms/\2 \1/p' | awk '{t=$1;$1="";n[$0]++;s[$0]+=t;if(t>m[$0])m[$0]=t} END{for(k in n)print m[k],n[k],s[k],k}' | sort -rn | head -8
  echo "and after"
  tail -n +"${ready:-9999}" "$name.txt" | sed -n 's/.*SLOW Some("\(.*\)") \([0-9]*\) ms/\2 \1/p' | awk '{t=$1;$1="";n[$0]++;s[$0]+=t;if(t>m[$0])m[$0]=t} END{for(k in n)print m[k],n[k],s[k],k}' | sort -rn | head -5
}
play warm flashover A=1
play flashover flashover A=1
play perigee perigee A=1
play no-blaze flashover FV_SKIP=BlazeMaterial
play no-battle flashover FV_SKIP=Battle
play no-colony flashover FV_SKIP=Scarred
play nothing flashover FV_SKIP=Material
play landfall landfall A=1
grep -v "un-applied" flashover.txt | cut -c1-200 | head -120
exit 0
