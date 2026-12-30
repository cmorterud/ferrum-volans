#!/usr/bin/env bash
# Whether tonight's check has anything to do, for .github/workflows/nightly.yml: prints `go=yes` or `go=no`, the commit of
# the last night as `before`, and the number of the download that has its pictures as `kept`.
#
# A night is left out when nothing that the game is made of has changed. A run by hand always goes on.
set -euo pipefail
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
