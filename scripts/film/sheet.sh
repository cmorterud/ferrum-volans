#!/bin/bash
# sheet.sh NAME CLIP [cols] [n] [width]: contact sheet with clip frame index*every labels
f=/tmp/reel/out/$1/$2.mp4; cols=${3:-6}; n=${4:-24}; w=${5:-320}
total=$(ffprobe -v error -count_packets -select_streams v -show_entries stream=nb_read_packets -of csv=p=0 $f)
step=$(( (total + n - 1) / n )); [ $step -lt 1 ] && step=1
rows=$(( (total / step + cols - 1) / cols )); [ $rows -lt 1 ] && rows=1
ffmpeg -v error -y -i $f -vf "select='not(mod(n,$step))',scale=$w:-2,drawtext=text='%{eif\:(n*$step)\:d}':x=4:y=4:fontsize=16:fontcolor=yellow:box=1:boxcolor=black@0.5,tile=${cols}x$rows" -fps_mode passthrough -frames:v 1 -q:v 3 /tmp/reel/out/$1-$2.jpg </dev/null
echo "$1/$2 total $total frames, step $step"
