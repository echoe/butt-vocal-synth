#!/usr/bin/env bash
# Build Butt.clap, Butt.vst3 and Butt.component on macOS, as universal binaries, into
# target/bundled-butt. All three bundles hold the same dylib. Signed with $BUTT_SIGN_IDENTITY
# when it's set, and ad hoc otherwise.
#
#   crates/butt-plugin/macos/build.sh           build
#   crates/butt-plugin/macos/build.sh --install build, then copy into ~/Library/Audio/Plug-Ins
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
targets=(aarch64-apple-darwin x86_64-apple-darwin)
out=target/bundled-butt
here=crates/butt-plugin/macos

libs=()
for target in "${targets[@]}"; do
  cargo build -p butt-plugin --release --target "$target"
  libs+=("target/$target/release/libbutt_plugin.dylib")
done
lipo -create "${libs[@]}" -output target/libbutt_plugin.universal.dylib
lipo -info target/libbutt_plugin.universal.dylib

mkdir -p "$out"

bundle() { # extension, Info.plist template
  local dir="$out/Butt.$1"
  rm -rf "$dir"
  mkdir -p "$dir/Contents/MacOS"
  mkdir -p "$dir/Contents/Resources"
  cp target/libbutt_plugin.universal.dylib "$dir/Contents/MacOS/Butt"
  cp LICENSE "$dir/Contents/Resources/"
  sed "s/@VERSION@/$version/g" "$here/$2" > "$dir/Contents/Info.plist"
  printf 'BNDL????' > "$dir/Contents/PkgInfo"
  if [ -n "${BUTT_SIGN_IDENTITY:-}" ]; then
    codesign --force --options runtime --timestamp --sign "$BUTT_SIGN_IDENTITY" "$dir"
  else
    codesign --force --sign - "$dir"
  fi
  plutil -lint "$dir/Contents/Info.plist"
}
bundle clap Info.clap.plist
bundle vst3 Info.vst3.plist
bundle component Info.component.plist

if [ "${1:-}" = "--install" ]; then
  base="$HOME/Library/Audio/Plug-Ins"
  for pair in clap:CLAP vst3:VST3 component:Components; do
    mkdir -p "$base/${pair#*:}"
    rm -rf "$base/${pair#*:}/Butt.${pair%:*}"
    cp -R "$out/Butt.${pair%:*}" "$base/${pair#*:}/"
  done
  killall -9 AudioComponentRegistrar 2>/dev/null || true
  echo "installed into $base"
fi

