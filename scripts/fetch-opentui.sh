#!/bin/sh
# Downloads the official OpenTUI native library that matches the pinned crate.
# Not needed inside the Nix shell, which provides it.
set -eu
version=0.9.19
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) platform=darwin-arm64 sum=101f670350c17bce1d6c286feb1ea6cc3ca537527bb0673b08755f272bebdf7b ;;
  Linux-x86_64) platform=linux-x64 sum=0605fc5730ecfbd6a115ae339e1a149c03f6f65df0e3b47304d502f3110d90f3 ;;
  *) echo "unsupported platform: $(uname -sm)" >&2; exit 1 ;;
esac
cd "$(dirname "$0")/.."
archive="vendor/opentui-native-v$version-$platform.zip"

verify() {
  if command -v sha256sum >/dev/null; then echo "$sum  $archive" | sha256sum -c -
  else echo "$sum  $archive" | shasum -a 256 -c -; fi
}

mkdir -p vendor
if ! { [ -f "$archive" ] && verify >/dev/null 2>&1; }; then
  curl -fL -o "$archive" "https://github.com/anomalyco/opentui/releases/download/v$version/$(basename "$archive")"
fi
verify
unzip -qo "$archive" -d vendor/opentui-native
echo "ready: vendor/opentui-native"
