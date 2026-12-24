#!/bin/sh
# Stand-in for InfoPanel.Sensors.Libre, linked beside a program under test: it writes what
# it is told in "<its path>.log" and answers with the lines of "<its path>.lines".
log="$0.log"
echo run >>"$log"
IFS= read -r start
echo "$start" >>"$log"
sed -n '1,3p' "$0.lines"
while IFS= read -r command; do
    echo "$command" >>"$log"
    case $command in *'"stop"'*) break ;; esac
done
echo exited >>"$log"
