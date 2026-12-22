#!/bin/bash
# cloud-init user script for one runner VM (launch.sh fills in the config).
# The just-in-time config registers a runner that takes exactly one job and
# then unregisters itself. teardown.sh deletes the VM afterwards.
set -eu
sudo -u runner -H bash -c 'cd /opt/actions-runner && exec ./run.sh --jitconfig "$0"' '__JITCONFIG__' \
  > /var/log/actions-runner.log 2>&1
