#!/bin/sh
# Stand-in for InfoPanel.Sensors.Libre in the tests: replays the lines recorded from the
# C# serializer. Usage: fake_helper.sh <mode> <log> <libre_protocol.jsonl>
mode=$1
log=$2
lines=$3

say() { sed -n "$1p" "$lines"; }
catalog_and_values() { say 1; say 2; say 3; }
serve() {
    while IFS= read -r command; do
        echo "$command" >>"$log"
        case $command in
        *'"storage"'*) say 4; say 5 ;;
        *'"stop"'*) break ;;
        esac
    done
    echo exited >>"$log"
}

echo "run $mode" >>"$log"
# "exec sleep" so that killing the helper also closes its pipes.
[ "$mode" = mute ] && exec sleep 30
IFS= read -r start
echo "$start" >>"$log"

case $mode in
normal)
    catalog_and_values
    serve
    ;;
crash)
    catalog_and_values
    echo "boom" >&2
    exit 3
    ;;
hang)
    catalog_and_values
    exec sleep 30
    ;;
garbage)
    echo 'not json'
    echo '{"t":"mystery"}'
    say 1
    head -c 5000000 /dev/zero | tr '\0' x
    echo
    printf '\377\376\n'
    say 2
    say 5
    say 3
    say 6
    serve
    ;;
wrongproto)
    echo '{"t":"hello","proto":2,"lhm":"x","elevated":false}'
    exec sleep 30
    ;;
esac
