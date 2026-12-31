#!/usr/bin/env bash
# Whether tonight's check has anything to do, for .github/workflows/nightly.yml: prints `go=yes` or `go=no`, the commit of
# the last night as `before`, and the number of the download that has its pictures as `kept`.
#
# A night is left out when nothing that the game is made of has changed. A run by hand always goes on. Many start by themselves in
# a night, because no single one can be relied on. So one has nothing to do either if another is still playing, or if one that started by
# itself has played already: within the last twelve hours, or twenty for one that comes by day. Those that ended within ten
# minutes didn't play. By day only the schedule's go on at all, as they are late ones of the night.
set -euo pipefail
if [ "$EVENT" != workflow_dispatch ]; then
  # From midnight to nine in Detroit, in winter.
  hour=$((10#${HOUR:-$(date -u +%H)}))
  within=12
  if [ "$hour" -lt 5 ] || [ "$hour" -ge 14 ]; then
    within=20
    if [ "$EVENT" != schedule ]; then
      echo "It isn't night." >&2
      printf 'go=no\nbefore=\nkept=\n'
      exit
    fi
  fi
  played="$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/nightly.yml/runs?branch=main&per_page=100" |
    jq -r --argjson own "$GITHUB_RUN_ID" --argjson within "$within" '
    [.workflow_runs[] | select(.id < $own and .conclusion != "cancelled" and (.created_at | fromdate) > now - $within * 3600)
      | select(.status != "completed" or (.event != "workflow_dispatch" and (.updated_at | fromdate) - (.run_started_at | fromdate) > 600))]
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
  elif [ "$EVENT" != workflow_dispatch ] && git diff --quiet "$before" HEAD -- crates designs vendor Cargo.toml Cargo.lock rust-toolchain.toml \
    scripts/nightly scripts/no_draw scripts/processor_time.sh .github/workflows/nightly.yml; then
    go=no
    echo "Nothing of the game has changed since the last night, ${before::7}." >&2
  fi
fi
echo "go=$go"
echo "before=$before"
echo "kept=$kept"
