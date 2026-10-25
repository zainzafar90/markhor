#!/bin/sh
echo ready

while read -r input; do
    :
done

if [ -d .oauth_refresh.lock ]; then
    touch early-eof
fi

while [ -d .oauth_refresh.lock ]; do
    sleep 0.01
done
