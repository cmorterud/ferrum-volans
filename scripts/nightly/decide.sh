#!/usr/bin/env bash
# Whether tonight's check has anything to do, for .github/workflows/nightly.yml: prints `go=yes` or `go=no`, the commit of
# the last night as `before`, and the number of the download that has its pictures as `kept`.
#
# A night is left out when nothing that the game is made of has changed. A run by hand always goes on. The schedule asks for many
# runs a night, because GitHub drops most of them. So one that isn't the first of its night has nothing to do either: another
# is still playing, or one of the schedule's played within twelve hours. Those that ended within ten minutes didn't play.
set -euo pipefail
if [ "$EVENT" = schedule ]; then
  played="$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/nightly.yml/runs?branch=main&per_page=100" | jq -r --argjson own "$GITHUB_RUN_ID" '
    [.workflow_runs[] | select(.id < $own and .conclusion != "cancelled" and (.created_at | fromdate) > now - 12 * 3600)
      | select(.status != "completed" or (.event == "schedule" and (.updated_at | fromdate) - (.run_started_at | fromdate) > 600))]
    | first // empty | .html_url')"
  if [ -n "$played" ]; then
    echo "This night is played already: $played" >&2
    printf 'go=no\nbefore=\nkept=\n'
    exit
  fi
fi
kept="$(gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=nightly-kept&per_page=50" \
  --jq '[.artifacts[] | select(.expired == false and .workflow_run.head_branch == "main")] | sort_by(.created_at) | last // empty | "\(.id) \(.workflow_run.head_sha)"')"
before="${kept#* }"
kept="${kept% *}"
go=yes
if [ -n "$before" ]; then
  # A commit that isn't there any more is as good as none.
  if ! git cat-file -e "$before^{commit}" 2> /dev/null; then
    before=""
  elif [ "$EVENT" = schedule ] && git diff --quiet "$before" HEAD -- crates designs vendor Cargo.toml Cargo.lock rust-toolchain.toml \
    scripts/nightly scripts/no_draw scripts/processor_time.sh .github/workflows/nightly.yml; then
    go=no
    echo "Nothing of the game has changed since the last night, ${before::7}." >&2
  fi
fi
echo "go=$go"
echo "before=$before"
echo "kept=$kept"
