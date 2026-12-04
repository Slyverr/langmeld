#!/usr/bin/env bash
# Prints the size of a WebAssembly module, and adds it to the summary of a workflow run.
# Usage: size.sh NAME MODULE
set -euo pipefail

bytes=$(wc -c <"$2")
gzipped=$(gzip -9c "$2" | wc -c)
report="WebAssembly size of $1: $((bytes / 1000)) kB, $((gzipped / 1000)) kB gzipped"
echo "$report"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  echo "$report" >>"$GITHUB_STEP_SUMMARY"
fi
