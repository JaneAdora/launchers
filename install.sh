#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
mkdir -p "$HOME/.local/bin"
for bin in gst; do
  install -m 0755 "target/release/$bin" "$HOME/.local/bin/$bin"
  echo "installed $bin"
done
