#!/usr/bin/env bash
# Makes a folder all that there is on the branch "nightly", in one commit without a history, so that pictures don't pile up:
#
#     scripts/nightly/publish.sh <folder>
#
# It tells the next steps of the job which commit that is.
set -euo pipefail
export GIT_INDEX_FILE="$RUNNER_TEMP/nightly-index"
export GIT_AUTHOR_NAME='github-actions[bot]' GIT_AUTHOR_EMAIL='41898282+github-actions[bot]@users.noreply.github.com'
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
git_dir="$(git rev-parse --absolute-git-dir)"
# The job has only scripts/nightly checked out, and git would leave out every other folder without --sparse.
git --git-dir="$git_dir" --work-tree="$1" add --sparse --all .
commit="$(git commit-tree "$(git write-tree)" -m "Nightly check of ${GITHUB_SHA::7}")"
git push --force origin "$commit:refs/heads/nightly"
echo "commit=$commit" >> "$GITHUB_OUTPUT"
