#!/bin/sh
# Stands for an ffmpeg that stops after four frames of the first play of a video, as when
# it is killed or a share drops; then it is the real one. How it leaves is in the name.
for arg; do
    case "$arg" in
        file:*) video=${arg#file:} ;;
        rawvideo) play=yes ;;
    esac
done
if [ -n "$play" ] && [ ! -e "$video.broke" ]; then
    : > "$video.broke"
    # Four frames of 64 by 48.
    ffmpeg "$@" 2>/dev/null | head -c 49152
    case "$video" in
        *dies*) exit 1 ;;
        *complains*) echo "read error" >&2 ;;
    esac
    exit 0
fi
exec ffmpeg "$@"
