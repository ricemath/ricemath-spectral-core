#!/usr/bin/env bash
# Kept for old callers: csharp/pack.sh packs the package and replays the fixtures against it.
set -euo pipefail
exec bash "$(dirname "$0")/pack.sh" "$@"
