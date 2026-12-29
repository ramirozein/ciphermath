#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
ndk=${ANDROID_NDK_HOME:-${ANDROID_HOME:?Set ANDROID_HOME}/ndk/28.2.13676358}
case "$(uname)" in
  Linux) host=linux-x86_64 ;;
  Darwin) host=darwin-x86_64 ;;
  *) echo 'Build Android on Linux or macOS' >&2; exit 1 ;;
esac
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
for arch in aarch64 x86_64; do
  abi=arm64-v8a
  if [[ $arch == x86_64 ]]; then abi=x86_64; fi
  target=$arch-linux-android
  key=${target//-/_}
  upper=$(echo "$key" | tr '[:lower:]' '[:upper:]')
  cc="$bin/${target}24-clang"
  env "CC_$key=$cc" "AR_$key=$bin/llvm-ar" "CARGO_TARGET_${upper}_LINKER=$cc" \
    cargo build --locked --release --target "$target" -p ciphermath-ffi
  dest="app/androidApp/build/rust/$abi"
  mkdir -p "$dest"
  "$bin/llvm-strip" -o "$dest/libciphermath_ffi.so" "target/$target/release/libciphermath_ffi.so"
done
