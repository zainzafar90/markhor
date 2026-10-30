#!/bin/sh
: > probe-started
read -r initialize
: > handshake-read
mkdir .oauth_refresh.lock

delay=0.4

if [ -f no-answer ]; then
    delay=5
fi

(
    sleep "$delay"
    touch refresh-settled
    rmdir .oauth_refresh.lock
) &

if [ ! -f no-answer ]; then
    printf '%s\n' '{"type":"control_response","response":{"subtype":"success","request_id":"markhor-commands","response":{"commands":[]}}}'
fi

while read -r input; do
    :
done

if [ -d .oauth_refresh.lock ]; then
    touch early-eof
fi

wait
