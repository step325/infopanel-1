#!/bin/sh
# Stands for ffmpeg in tests/failure.rs. It does what the name of the video asks, and
# writes one line beside the video every time it is run to play it.
for arg; do
    case "$arg" in
        -encoders) echo " VF...D rawvideo             raw video"; exit 0 ;;
        file:*) video=${arg#file:} ;;
        rawvideo) play=yes ;;
    esac
done
if [ -z "$play" ]; then
    echo "Input #0, fake, from 'x':" >&2
    echo "  Duration: 00:00:10.00, start: 0.0" >&2
    echo "  Stream #0:0: Video: fake, bgra, 4x2, 10 fps, 10 tbr" >&2
    exit 1
fi
echo run >> "$video.runs"
case "$video" in
    *fails*) echo "decoder exploded" >&2; exit 1 ;;
    *empty*) exit 0 ;;
    *silent*) exec sleep 60 ;;
    # One frame of 4 by 2, then nothing.
    *stalls*) head -c 32 /dev/zero; exec sleep 60 ;;
    # One frame, then gone for the next four runs, as a share that drops and comes back.
    *gap*)
        run=$(wc -l < "$video.runs")
        if [ "$run" -ge 2 ] && [ "$run" -le 5 ]; then
            echo "share gone" >&2
            exit 1
        fi
        head -c 32 /dev/zero ;;
esac
