#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
mkdir -p "$HOME/.local/bin"
for bin in gst clip proc; do
  install -m 0755 "target/release/$bin" "$HOME/.local/bin/$bin"
  echo "installed $bin"
done
# 1Password picker: cargo target is `onepw`, installed as the command `1p` so it
# never collides with the 1Password CLI's own `op` wrapper at ~/.local/bin/op.
install -m 0755 "target/release/onepw" "$HOME/.local/bin/1p"
echo "installed 1p"
