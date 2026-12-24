#!/bin/sh
# Stands for a build of ffmpeg without encoders, like the one the original ships: it can
# describe a video and cannot write it.
for arg; do
    if [ "$arg" = -encoders ]; then
        echo "Encoders:"
        echo " ------"
        exit 0
    fi
done
echo "Input #0, fake, from 'x':" >&2
echo "  Stream #0:0: Video: fake, bgra, 4x2, 10 fps, 10 tbr" >&2
exit 1
