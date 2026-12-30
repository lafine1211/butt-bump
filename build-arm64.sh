#!/bin/sh
# CardputerZERO 向けに Docker で組み立てる。
set -eu
# この端末の CPU(BCM2837)には、暗号用の命令(aes、sha2)がない
cd "$(dirname "$0")"
docker run --rm --platform linux/arm64 -v "$PWD:/w" -v butt-bump-cargo:/usr/local/cargo/registry -w /w \
  -e CARGO_TARGET_DIR=/w/target-arm64 -e RUSTFLAGS="-C target-cpu=cortex-a53 -C target-feature=-aes,-sha2" rust:1-bookworm cargo build --release --bin butt-bump
