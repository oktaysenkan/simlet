#!/bin/sh
# Checks format, code and layers. `./lint.sh --fix` formats and fixes what it can first.
set -e
cd "$(dirname "$0")"
if [ "$1" = "--fix" ]; then
    cargo clippy --fix --allow-dirty --allow-staged --all-targets
    cargo fmt
fi
cargo fmt --check
cargo clippy --all-targets -- -D warnings
arch-lint check
