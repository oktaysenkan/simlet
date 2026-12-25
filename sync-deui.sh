#!/bin/sh
# Copies deui's built tokens from a local checkout into assets/deui.
# Run `pnpm build` in deui first if its tokens changed.
set -e
cd "$(dirname "$0")"
tokens="${DEUI_DIR:-$HOME/Developer/Personal/deui}/packages/tokens"
cp "$tokens/dist/light.json" "$tokens/dist/dark.json" assets/deui/
