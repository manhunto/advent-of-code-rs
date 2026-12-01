#!/usr/bin/env bash
# Sets SESSION_COOKIE_ENV_VAR in .env from the clipboard (or from the first argument).
#
# Accepts any text containing the cookie, e.g.:
#   - the raw value copied from DevTools -> Application -> Cookies -> session
#   - "Copy as cURL" / request headers from DevTools -> Network (contains "session=...")
set -euo pipefail

ENV_FILE="${ENV_FILE:-.env}"
VAR_NAME="SESSION_COOKIE_ENV_VAR"

input="${1:-$(pbpaste)}"

session="$(grep -oE 'session=[0-9a-f]+' <<<"$input" | head -n1 | cut -d= -f2 || true)"
if [[ -z "$session" ]]; then
  session="$(grep -oE '[0-9a-f]{64,}' <<<"$input" | head -n1 || true)"
fi

if [[ -z "$session" ]]; then
  echo "❌ No session cookie found in the clipboard/argument." >&2
  echo "   Copy the 'session' cookie value from DevTools (Application -> Cookies -> https://adventofcode.com)." >&2
  exit 1
fi

masked="${session:0:6}…${session: -4}"

if [[ "${SKIP_VERIFY:-0}" != "1" ]]; then
  page="$(curl -fs -b "session=$session" https://adventofcode.com/ || true)"
  if ! grep -q 'class="user"' <<<"$page"; then
    echo "❌ Cookie $masked is not accepted by adventofcode.com (expired or wrong value)." >&2
    echo "   Run with SKIP_VERIFY=1 to save it anyway." >&2
    exit 1
  fi
fi

tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT
[[ -f "$ENV_FILE" ]] && grep -v "^${VAR_NAME}=" "$ENV_FILE" > "$tmp" || true
printf '%s=%s\n' "$VAR_NAME" "$session" >> "$tmp"
mv "$tmp" "$ENV_FILE"
chmod 600 "$ENV_FILE"

echo "✅ Saved $VAR_NAME=$masked to $ENV_FILE"
