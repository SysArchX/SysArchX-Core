#!/usr/bin/env bash
set -euo pipefail
# Requires: rustup target add aarch64-linux-android; cargo install cargo-apk; ANDROID_NDK_HOME/ANDROID_SDK_ROOT set
cd "$(dirname "$0")/../crates/sysarch-desktop"
cargo apk build --release --lib
