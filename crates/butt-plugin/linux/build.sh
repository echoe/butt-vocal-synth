#!/usr/bin/env bash
# Build Butt.clap and Butt.vst3 for Linux (x86_64) into target/bundled-butt.
# The editor is drawn in Rust (egui), so there is no web page to build first.
#
#   crates/butt-plugin/linux/build.sh [--install]
#   --install  copy into ~/.clap and ~/.vst3
set -euo pipefail
cd "$(dirname "$0")/../../.."

cargo build --release -p butt-plugin

out=target/bundled-butt
rm -rf "$out"
mkdir -p "$out/Butt.vst3/Contents/x86_64-linux" "$out/Butt.vst3/Contents/Resources"
cp target/release/libbutt_plugin.so "$out/Butt.clap"
cp target/release/libbutt_plugin.so "$out/Butt.vst3/Contents/x86_64-linux/Butt.so"
cp LICENSE "$out/Butt.vst3/Contents/Resources/" 2>/dev/null || true

for arg in "$@"; do
  case "$arg" in
    --install)
      mkdir -p "$HOME/.clap" "$HOME/.vst3"
      rm -rf "$HOME/.vst3/Butt.vst3"
      cp "$out/Butt.clap" "$HOME/.clap/"
      cp -R "$out/Butt.vst3" "$HOME/.vst3/"
      echo "installed into ~/.clap and ~/.vst3"
      ;;
  esac
done

