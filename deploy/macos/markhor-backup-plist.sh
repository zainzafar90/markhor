#!/usr/bin/env bash
#   render_backup_plist LABEL LOG_FILE BINARY DATA_DIR
# daily 03:00; launchd runs a missed job at wake

backup_label="local.markhor.backup"
backup_plist="$HOME/Library/LaunchAgents/$backup_label.plist"
backup_script='d="$2"; mkdir -p "$d/backups" && "$1" backup --data-dir "$d" --to "$d/backups/markhor-$(date -u +%Y%m%dT%H%M%SZ).db" && find "$d/backups" -name "markhor-*.db" -mtime +14 -delete'

render_backup_plist() {
  local label="$1" log_file="$2" binary="$3" data_dir="$4"

  echo '<?xml version="1.0" encoding="UTF-8"?>'
  echo '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">'
  echo '<plist version="1.0"><dict>'
  echo "  <key>Label</key><string>$(xml "$label")</string>"
  echo '  <key>ProgramArguments</key><array>'
  echo '    <string>/bin/sh</string><string>-c</string>'
  echo "    <string>$(xml "$backup_script")</string><string>sh</string>"
  echo "    <string>$(xml "$binary")</string><string>$(xml "$data_dir")</string>"
  echo '  </array>'
  echo '  <key>StartCalendarInterval</key><dict><key>Hour</key><integer>3</integer><key>Minute</key><integer>0</integer></dict>'
  echo "  <key>StandardErrorPath</key><string>$(xml "$log_file")</string>"
  echo '</dict></plist>'
}

install_backup_agent() {
  run launchctl bootout "$domain/$backup_label" 2>/dev/null || true
  write_file "$backup_plist" 644 "$(render_backup_plist "$backup_label" "$log_dir/backup.log" "$bin_dir/markhor" "$data_dir")"
  run launchctl bootstrap "$domain" "$backup_plist" || fail "backup agent failed; run: launchctl bootstrap $domain $backup_plist"
}

remove_backup_agent() {
  run launchctl bootout "$domain/$backup_label" 2>/dev/null || true
  run rm -f "$backup_plist"
}
