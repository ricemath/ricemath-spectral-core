#!/usr/bin/env bash
# The tool check of the gate. Source this file, then call: require_tools TOOL...
# It names every missing tool in one run, then returns 1.
require_tools() {
  local missing=0 tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool" >&2
      missing=1
    fi
  done
  return "$missing"
}
