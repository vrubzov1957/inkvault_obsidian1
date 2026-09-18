#!/usr/bin/env bash
set -eu
if command -v python3 >/dev/null 2>&1; then
  exec python3 "$@"
fi
if command -v python >/dev/null 2>&1; then
  exec python "$@"
fi
if command -v py >/dev/null 2>&1; then
  exec py -3 "$@"
fi
echo "ERROR: Python 3 is required for portable archive creation." >&2
exit 1
