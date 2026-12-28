#!/bin/bash
# run.sh NAME [args...]: films plans/NAME.toml small, prints where the clips are
name=$1; shift
out=/tmp/reel/out/$name; mkdir -p $out /tmp/reel/w/$name; cd /tmp/reel/w/$name
args=$(sed -n 's/^#args //p' /tmp/reel/plans/$name.toml)
bin=${BIN:-/tmp/reel/mech-app}
REEL=/tmp/reel/plans/$name.toml REEL_LOG=1 REEL_EVERY=${EVERY:-6} REEL_RATE=${RATE:-10} REEL_CODEC="-c:v libx264 -preset ultrafast -crf 20 -pix_fmt yuv420p" RUST_LOG=warn \
 timeout ${LIMIT:-1500} $bin --no-window ${SIZE:-640x360} --autotest 400 --shots $out --only-shots $args "$@" > $out/log.txt 2>&1
echo "$name exit $? $(ls $out)"
