#!/usr/bin/env bash
# Builds the WebAssembly package, with its TypeScript types, into www/pkg.
set -euo pipefail

cd "$(dirname "$0")"
wasm-pack build --release --target web --out-dir www/pkg --out-name web
