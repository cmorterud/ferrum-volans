#!/usr/bin/env bash
# Deletes this run's GPU VM and its runner registration, whatever happened.
# env: NAME, RUNNER_ID (may be empty), GH_TOKEN
set -uo pipefail
here=$(dirname "$0")
# shellcheck source=common.sh
. "$here/common.sh"
: "${NAME:?}"
delete_vm "$NAME"
if [ -n "${RUNNER_ID:-}" ]; then
  # Gone already after a finished job; still registered if the VM never picked one up.
  gh api -X DELETE "repos/$REPO/actions/runners/$RUNNER_ID" 2>/dev/null || true
fi
# `az resource list` refuses --tag together with -g, so the query filters. The
# names catch a disk without the tag. A list that fails is an error, never
# "nothing left". Azure can list a deleted resource for a little while, so look again.
query="[?tags.\"gpu-runner\"=='$NAME' || name=='$NAME' || name=='$NAME-nic' || name=='$NAME-ip' || name=='$NAME-os'].name"
for look in 1 2 3 4 5 6; do
  [ "$look" = 1 ] || sleep "${TEARDOWN_POLL_SECONDS:-15}"
  if ! left=$(az resource list -g "$RG" --query "$query" -o tsv); then
    echo "::error::Could not ask Azure what is left of $NAME, so it may still be running and costing money. Check $RG; the sweep will retry."
    exit 1
  fi
  [ -n "$left" ] || break
done
if [ -n "$left" ]; then
  echo "::error::Still in Azure for $NAME: ${left//$'\n'/, }. The sweep will retry."
  exit 1
fi
echo "Deleted $NAME."
