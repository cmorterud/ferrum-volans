#!/usr/bin/env bash
# The system libraries Bevy and the sound output need on Ubuntu, plus any named as arguments. Tries again when the
# package mirror fails, which should not fail a check that merging depends on.
set -euo pipefail

for attempt in 1 2 3; do
  if sudo apt-get -o Acquire::Retries=5 update &&
    sudo apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
      libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev "$@"; then
    exit 0
  fi
  echo "Install attempt $attempt failed."
  if [ "$attempt" -lt 3 ]; then sleep 20; fi
done
exit 1
