#!/usr/bin/env bash
# Puts builds on a draft release named after the branch, "Builds of main", where scripts/play.sh finds them:
#
#     tools/builds/share.sh draft          # makes the draft if there is none, and says its number
#     tools/builds/share.sh add ARCHIVE    # puts one system's archive on the draft with the number $DRAFT
#
# It runs in .github/workflows/builds.yml and reads what GitHub sets there. A draft is seen only by people who may write to the
# repository. Published, everybody could download what is on it, so a published release is never added to.
set -euo pipefail

# How many builds of each system stay.
KEEP=3
name="Builds of $GITHUB_REF_NAME"
releases="repos/$GITHUB_REPOSITORY/releases"

case "$1" in
  draft)
    draft="$(NAME="$name" gh api "$releases?per_page=100" --jq '[.[] | select(.draft and .name == env.NAME) | .id] | min // empty')"
    if [ -z "$draft" ]; then
      draft="$(gh api "$releases" --jq .id -F draft=true -f name="$name" \
        -f tag_name="builds-of-${GITHUB_REF_NAME//\//-}" -f target_commitish="$GITHUB_REF_NAME" \
        -f body="The newest builds, for \`scripts/play.sh\`. Leave this a draft: only people who may write to the repository see one, and published, everybody could download these.")"
    fi
    echo "$draft"
    ;;
  add)
    file="$(basename "$2")"
    # ferrum-volans-mac.zip becomes ferrum-volans-mac-123-abc1234.zip: the run's number says which one is newer.
    system="${file#ferrum-volans-}"
    system="${system%%.*}"
    ending="${file#*.}"
    as="ferrum-volans-$system-$GITHUB_RUN_NUMBER-${GITHUB_SHA::7}.$ending"
    [ "$(gh api "$releases/$DRAFT" --jq .draft)" = true ] || { echo "::error::$name isn't a draft any more."; exit 1; }

    there() {
      SYSTEM="$system" gh api --paginate "$releases/$DRAFT/assets?per_page=100" --jq \
        '.[] | select(.name | startswith("ferrum-volans-" + env.SYSTEM + "-")) | [(.name | split("-")[3]), .id, .state, .name] | @tsv'
    }
    drop() {
      echo "Goes: $2"
      gh api -X DELETE "$releases/assets/$1"
    }
    # Left by an upload that broke off, or by an earlier try of this same run.
    there | while IFS=$'\t' read -r _ id state old; do
      if [ "$state" != uploaded ] || [ "$old" = "$as" ]; then drop "$id" "$old"; fi
    done
    gh api -X POST "https://uploads.github.com/$releases/$DRAFT/assets" --input "$2" -H "Content-Type: application/octet-stream" \
      -f name="$as" -f label="$system, ${GITHUB_SHA::7}: $(git log -1 --format=%s)" --jq '"Added: \(.name), \(.size / 1e6 | floor) MB"'
    there | sort -rn | tail -n +$((KEEP + 1)) | while IFS=$'\t' read -r _ id _ old; do drop "$id" "$old"; done
    ;;
  *) echo "draft or add?" >&2 && exit 2 ;;
esac
