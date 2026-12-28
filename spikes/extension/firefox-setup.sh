#!/bin/bash
# firefox-setup.sh add|remove : adds or removes the one small file that tells Firefox and Zen where the helper is.
set -e
F="$HOME/.mozilla/native-messaging-hosts/local.antigaming.spike.json"
HOST="$(cd "$(dirname "$0")" && pwd)/host.py"
case "$1" in
  add) mkdir -p "$(dirname "$F")"
       printf '{"name":"local.antigaming.spike","description":"Anti Gaming test","path":"%s","type":"stdio","allowed_extensions":["spike@antigaming.local"]}\n' "$HOST" > "$F"
       echo "Added $F" ;;
  remove) rm -f "$F"; rmdir --ignore-fail-on-non-empty "$(dirname "$F")" 2>/dev/null || true; echo "Removed" ;;
  *) echo "Use: $0 add|remove"; exit 1 ;;
esac
