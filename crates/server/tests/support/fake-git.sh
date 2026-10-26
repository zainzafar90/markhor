#!/bin/sh
if [ "$1" = "fetch" ]; then
  remote=$(cat "${FAKE_GH_DIR:?}/fetch-remote") || exit 1
  exec /usr/bin/git -c "url.$remote.insteadOf=https://github.com/zain/site.git" "$@"
fi

exec /usr/bin/git "$@"
