#!/usr/bin/env bash
# Renders the launchd agent plist; sourced by install.sh.
#   render_plist LABEL LOG_FILE SETTINGS PROGRAM [ARG]...
# SETTINGS lines become environment variables except the four the arguments carry.

xml() { printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g'; }

render_plist() {
  local label="$1" log_file="$2" settings="$3"
  shift 3

  echo '<?xml version="1.0" encoding="UTF-8"?>'
  echo '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">'
  echo '<plist version="1.0"><dict>'
  echo "  <key>Label</key><string>$(xml "$label")</string>"
  echo '  <key>ProgramArguments</key><array>'
  for arg in "$@"; do echo "    <string>$(xml "$arg")</string>"; done
  echo '  </array>'

  echo '  <key>EnvironmentVariables</key><dict>'
  printf '%s\n' "$settings" | grep -E '^[A-Za-z_][A-Za-z0-9_]*=' | grep -Ev '^MARKHOR_(DATA_DIR|BIND|HARNESS_ARGS|PEER_ARGS)=' |
    while IFS='=' read -r key value; do
      echo "    <key>$key</key><string>$(xml "$value")</string>"
    done
  echo '  </dict>'

  echo '  <key>RunAtLoad</key><true/>'
  # restart on failure, e.g. Tailscale not up yet
  echo '  <key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>'
  echo '  <key>ThrottleInterval</key><integer>5</integer>'
  # stdout carries the token; never log it
  echo '  <key>StandardOutPath</key><string>/dev/null</string>'
  echo "  <key>StandardErrorPath</key><string>$(xml "$log_file")</string>"
  echo '</dict></plist>'
}
