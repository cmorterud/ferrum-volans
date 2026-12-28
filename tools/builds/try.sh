#!/usr/bin/env bash
# Unpacks a build and tries it the way a friend would have it, on the system that it is for:
#
#     tools/builds/try.sh linux|macos|windows ARCHIVE OUT
#
# It plays a scripted fight without a window and with one, and makes the game crash on purpose. In OUT it leaves pictures,
# the logs and the crash report. It fails if the game doesn't get to the end of a fight, writes outside of its own
# folder, or leaves no report, and if the report names somebody.
#
# It uses the game's own folder of whoever runs it. On a computer that somebody plays on, that one's settings are in there.
set -euo pipefail
system="$1"
archive="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
mkdir -p "$3"
out="$(cd "$3" && pwd)"
there="$(mktemp -d)"

fail() {
  echo "::error::$1"
  exit 1
}

case "$system" in
  linux)
    tar xzf "$archive" -C "$there"
    program="$there/ferrum volans/ferrum-volans"
    data="${XDG_DATA_HOME:-$HOME/.local/share}/ferrum volans"
    echo "It needs these of the system:"
    ldd "$program"
    ldd "$program" | grep "not found" && fail "A library is missing."
    ;;
  macos)
    ditto -x -k "$archive" "$there"
    app="$there/ferrum volans/ferrum volans.app"
    program="$app/Contents/MacOS/ferrum-volans"
    data="$HOME/Library/Application Support/ferrum volans"
    codesign --verify --strict --verbose=2 "$app"
    codesign --display --verbose=2 "$app"
    otool -L "$program"
    # It is not registered with Apple, so this says no. It is here to be read.
    spctl --assess --type execute --verbose "$app" || true
    ;;
  windows)
    # The one that comes with Windows.
    "$(cygpath "$SYSTEMROOT")/System32/tar.exe" -xf "$(cygpath -w "$archive")" -C "$(cygpath -w "$there")"
    program="$there/ferrum volans/ferrum volans.exe"
    data="$(cygpath "$LOCALAPPDATA")/ferrum volans"
    grep -qia "vcruntime140" "$program" && fail "It needs a package of Microsoft's that not everybody has."
    ;;
  *) fail "Which system?" ;;
esac
cp "$there/ferrum volans/"*.txt "$out"
# Also when it goes wrong, and then above all.
trap 'cp "$data/crashes/"*.txt "$data/logs/last-run.log" "$out" 2> /dev/null || true' EXIT
# Started with a double click, the folder it starts in is anywhere.
elsewhere="$(mktemp -d)"
cd "$elsewhere"

# Longer than the slowest of GitHub's machines takes, which draw without a graphics card.
patience=1200

# How much memory the system still has, and how much the game takes, in MB, until it is stopped.
watch_memory() {
  case "$system" in
    windows)
      powershell -NoProfile -Command '
        while ($true) {
          $all = Get-CimInstance Win32_OperatingSystem
          $game = Get-Process "ferrum volans" -ErrorAction SilentlyContinue | Select-Object -First 1
          "{0:HH:mm:ss} free {1:n0}, free with the page file {2:n0}, game {3:n0}, in memory {4:n0}" -f (Get-Date),
            ($all.FreePhysicalMemory / 1kb), ($all.FreeVirtualMemory / 1kb), ($game.PrivateMemorySize64 / 1mb), ($game.WorkingSet64 / 1mb)
          Start-Sleep 5
        }'
      ;;
    *) while sleep 5; do ps -A -o rss=,comm= | awk -v at="$(date +%T)" '/ferrum-volans/ { print at, "in memory", int($1 / 1024) }'; done ;;
  esac
}

# How it went, and what the game says about it.
play() {
  local name="$1" code=0
  shift
  local from=$SECONDS
  "$@" > "$out/$name.txt" 2>&1 &
  local game=$!
  watch_memory > "$out/$name, memory.txt" 2>&1 &
  local watcher=$!
  while kill -0 "$game" 2> /dev/null; do
    if [ $((SECONDS - from)) -gt "$patience" ]; then
      kill -9 "$game" "$watcher" || true
      tail -20 "$out/$name.txt"
      fail "$name: still there after $patience s."
    fi
    sleep 1
  done
  wait "$game" || code=$?
  kill "$watcher" 2> /dev/null || true
  echo "$name: exit code $code after $((SECONDS - from)) s"
  grep -a "AdapterInfo\|ready to draw\|^autotest\|ERROR\|panicked" "$out/$name.txt" | cut -c 1-300 || true
  return "$code"
}

mkdir -p "$out/pictures"
play "without a window" "$program" --autotest 2 --no-window 960x540 --shots "$out/pictures" --every 40 ||
  { tail -40 "$out/without a window.txt"; fail "It didn't get to the end of a fight."; }
[ -n "$(ls "$out/pictures")" ] || fail "It took no pictures."

in_window=("$program")
if [ "$system" = linux ]; then in_window=(xvfb-run -a -s "-screen 0 1280x720x24" "$program"); fi
# As the Finder would start it.
if [ "$system" = macos ]; then in_window=(open -n -W "$app" --args); fi
rm -f "$data/logs/last-run.log"
play "in a window" "${in_window[@]}" --autotest 2 --graphics low ||
  { tail -40 "$out/in a window.txt"; fail "It didn't get to the end of a fight in a window."; }
cp "$data/logs/last-run.log" "$out/in a window.log" || fail "It left no log in $data."
grep -q "ready to draw" "$out/in a window.log" || { cat "$out/in a window.log"; fail "It never began to draw in a window."; }
[ ! -e "$data/crashes" ] || { cat "$data/crashes/"*; fail "It crashed in a window."; }

play "a crash on purpose" "$program" --no-window 640x360 --graphics low --autotest 30 --crash 1 && fail "It should have crashed."
report="$(ls "$data/crashes/"crash-*.txt)" || fail "It left no crash report in $data."
head -30 "$report"
grep -q "crashed on purpose" "$report" || fail "The report doesn't say what happened."
for name in "${USER:-}" "${USERNAME:-}" "$(hostname)"; do
  if [ -n "$name" ] && grep -iwF -- "$name" "$report"; then fail "The report names somebody."; fi
done

[ -z "$(ls "$elsewhere")" ] || { ls "$elsewhere"; fail "It wrote to the folder it was started from."; }
echo "What it keeps:"
(cd "$data" && find . -type f)
