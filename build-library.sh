#!/bin/zsh
set -euo pipefail
destination=${1:A}
cd "${0:A:h}"
rustup target add aarch64-apple-darwin x86_64-apple-darwin
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --lib --locked --release --target aarch64-apple-darwin --target x86_64-apple-darwin
mkdir -p "${destination:h}"
lipo -create "$CARGO_TARGET_DIR"/{aarch64,x86_64}-apple-darwin/release/libmac_app_updater.dylib -output "$destination"
