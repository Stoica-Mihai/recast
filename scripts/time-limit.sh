#!/usr/bin/env bash
# Run a command and stop it, with every process it started, at a time limit.
# A process that moves itself to another process group is out of reach.
#
# Usage: time-limit.sh SECONDS COMMAND [ARGUMENT...]
#
# Exits with the status of the command, or 124 when the limit stopped it.
# Plain bash 3.2, because macOS ships that and has no `timeout`.

limit=$1
shift

# Job control gives each background job a process group of its own.
set -m
"$@" </dev/null &
group=$!
# A limit that `sleep` rejects stops the command at once, not never.
(sleep "$limit"; kill -USR1 $$) &
timer=$!

# Ask the group to stop, and kill what is left of it after five seconds.
stop_group() {
    kill -TERM -- "-$group" 2>/dev/null || return
    for _ in {1..50}; do
        kill -0 -- "-$group" 2>/dev/null || return
        sleep 0.1
    done
    kill -KILL -- "-$group" 2>/dev/null
}

clean_up() {
    trap '' USR1
    # An error here means the group has already ended.
    kill -TERM -- "-$timer" 2>/dev/null
    stop_group
}

trap clean_up EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'echo "time limit: stopped after $limit seconds: $*" >&2; exit 124' USR1

wait "$group"
exit $?
