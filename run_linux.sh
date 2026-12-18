#!/usr/bin/env bash
set -e
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$DIR"

if [ -x "$DIR/buta-downloader" ]; then
    exec "$DIR/buta-downloader" "$@"
elif [ -x "$DIR/target/release/buta-downloader" ]; then
    exec "$DIR/target/release/buta-downloader" "$@"
else
    export PATH="$HOME/.cargo/bin:$PATH"
    cargo build --release
    cp -f "$DIR/target/release/buta-downloader" "$DIR/buta-downloader"
    exec "$DIR/buta-downloader" "$@"
fi
