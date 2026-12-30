#!/usr/bin/env bash
# Plays the newest build of main without building anything:
#
#     scripts/play.sh                  # whatever follows goes to the game, as after `cargo run --release --`
#     scripts/play.sh --arena drift
#
# GitHub makes a build for each system after every merge (.github/workflows/builds.yml). This downloads the newest one, unless it is
# here already, says which commit it is, and starts it. Without internet it starts the last one that it downloaded.
#
# The builds are on a draft release, which only people who may write to the repository can see. So it needs GitHub's own
# program, gh, signed in once with `gh auth login`.
#
# The game keeps its campaign, mechs and settings in this checkout, the same ones as with `cargo run`. The build is in `builds/`,
# which can be deleted at any time. BRANCH=name takes the builds of another branch, if somebody made any with `share`.
#
# It runs with the bash of macOS, which is from 2007, and in Git Bash on Windows.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
builds="$root/builds"
branch="${BRANCH:-main}"

case "$(uname -s)" in
  Darwin) system=mac job=macos program="ferrum volans.app/Contents/MacOS/ferrum-volans" ;;
  Linux) system=linux job=linux program="ferrum-volans" ;;
  MINGW* | MSYS* | CYGWIN*) system=windows job=windows program="ferrum volans.exe" ;;
  *) echo "There are builds for Mac, Windows and Linux only." >&2 && exit 1 ;;
esac
case "$system-$(uname -m)" in
  mac-arm64 | linux-x86_64 | windows-x86_64) ;;
  # A terminal that runs as if on an Intel chip says x86_64 on every Mac.
  mac-*) [ "$(sysctl -n hw.optional.arm64 2> /dev/null)" = 1 ] || { echo "The Mac build needs an Apple chip." >&2; exit 1; } ;;
  *) echo "There is no build for this kind of processor. Use cargo run --release." >&2 && exit 1 ;;
esac

say() { echo "$*" >&2; }

# What is here: builds/main/123-abc1234, with the build's title in the file `title`. The number is the run that made it.
mkdir -p "$builds/$branch"
here="$(cd "$builds/$branch" && ls -d [0-9]*-* 2> /dev/null | sort -n | tail -1)" || here=""

# Asks GitHub, and says why if that doesn't work. gh puts the repository of this checkout in for {owner} and {repo}.
ask() { gh api "$@" 2> "$builds/error"; }

# The newest build for this system, as: run, commit, number of the file, its size in MB, its checksum, title.
newest() {
  local draft
  draft="$(NAME="Builds of $branch" ask "repos/{owner}/{repo}/releases?per_page=100" \
    --jq '[.[] | select(.draft and .name == env.NAME) | .id] | min // empty')" || return 1
  [ -n "$draft" ] || return 0
  SYSTEM="$system" ask "repos/{owner}/{repo}/releases/$draft/assets?per_page=100" --jq '
    [.[] | select(.state == "uploaded" and (.name | startswith("ferrum-volans-" + env.SYSTEM + "-")))
      | (.name | split(".")[0] | split("-")) as $name
      | {run: ($name[3] | tonumber), commit: $name[4], id, size, digest, label}]
    | max_by(.run) // empty
    | [.run, .commit, .id, (.size / 1e6 | ceil), (.digest // "none"), (.label | sub("^[a-z]+, "; ""))] | @tsv'
}

# Says so if a newer merge than run $1 is still being built, or couldn't be.
later() {
  local id run commit minutes title state
  IFS=$'\t' read -r id run commit minutes title <<< "$(ask \
    "repos/{owner}/{repo}/actions/workflows/builds.yml/runs?branch=$branch&event=push&per_page=1" \
    --jq '.workflow_runs[] | [.id, .run_number, .head_sha[:7], ((now - (.created_at | fromdate)) / 60 | floor), .display_title] | @tsv')" || return 0
  [ -n "$run" ] && [ "$run" -gt "$1" ] || return 0
  state="$(JOB="Build for $job" ask "repos/{owner}/{repo}/actions/runs/$id/jobs" \
    --jq '.jobs[] | select(.name == env.JOB) | .conclusion // .status')" || return 0
  case "$state" in
    failure | timed_out) say "The newest merge couldn't be built ($commit: $title). See $(ask "repos/{owner}/{repo}/actions/runs/$id" --jq .html_url)" ;;
    success | cancelled) ;;
    *) say "A newer merge is still being built, since $minutes minutes ($commit: $title). Until it is there, you play the one before." ;;
  esac
}

checksum() { if command -v sha256sum > /dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }

# Downloads the build with the number $1 of $2 MB and unpacks it into $builds/$branch/$3. Only a whole one ever gets that name.
fetch() {
  local new="$builds/new" digest="$4" title="$5"
  rm -rf "$new"
  mkdir -p "$new/unpacked"
  say "Downloading $title ($2 MB)"
  # curl shows how far it is, which gh doesn't. The key goes in by a pipe, so that no list of running programs shows it.
  printf 'header = "Authorization: Bearer %s"\n' "$(gh auth token)" |
    curl --config - --fail --location --retry 3 --progress-bar --header "Accept: application/octet-stream" --output "$new/archive" \
      "https://api.github.com/repos/$(ask "repos/{owner}/{repo}" --jq .full_name)/releases/assets/$1" || return 1
  if [ "$digest" != none ] && [ "$digest" != "sha256:$(checksum "$new/archive")" ]; then
    say "What came isn't what GitHub has."
    return 1
  fi
  case "$system" in
    mac) ditto -x -k "$new/archive" "$new/unpacked" ;;
    linux) tar xzf "$new/archive" -C "$new/unpacked" ;;
    # The one that comes with Windows. Git Bash has no unzip, and its own tar can't read a zip file.
    windows) "$(cygpath "$SYSTEMROOT")/System32/tar.exe" -xf "$(cygpath -w "$new/archive")" -C "$(cygpath -w "$new/unpacked")" ;;
  esac || return 1
  [ -x "$new/unpacked/ferrum volans/$program" ] || { say "The game isn't in it."; return 1; }
  mv "$new/unpacked/ferrum volans" "$new/game"
  echo "$title" > "$new/game/title"
  mv "$new/game" "$builds/$branch/$3"
  rm -rf "$new"
}

if ! command -v gh > /dev/null; then
  say "This needs GitHub's program gh to look for a newer build. On a Mac: brew install gh, or see https://cli.github.com. Then: gh auth login"
elif ! gh auth token > /dev/null 2>&1; then
  say "gh isn't signed in, so this can't look for a newer build. Run: gh auth login"
elif ! found="$(newest)"; then
  say "Couldn't ask GitHub for a newer build: $(head -1 "$builds/error")"
elif [ -z "$found" ]; then
  say "GitHub has no build of $branch for this system. Either none is finished yet, or your account may not write to the repository."
else
  IFS=$'\t' read -r run commit id size digest title <<< "$found"
  if [ "$run-$commit" != "$here" ]; then
    if fetch "$id" "$size" "$run-$commit" "$digest" "$title"; then
      here="$run-$commit"
      # Windows doesn't delete a game that is still running. The next download does.
      find "$builds/$branch" -mindepth 1 -maxdepth 1 ! -name "$here" -exec rm -rf {} + 2> /dev/null || true
    else
      say "The download didn't work."
      rm -rf "$builds/new"
    fi
  fi
  later "$run"
fi

[ -n "$here" ] || { say "There is no build here to play. Until then: cargo run --release"; exit 1; }
say "Playing $(cat "$builds/$branch/$here/title")"
FERRUM_FOLDER="$root" exec "$builds/$branch/$here/$program" "$@"
