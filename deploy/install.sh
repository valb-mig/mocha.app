#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
prefix="$HOME/.local"
app="$root/apps/desktop/src-tauri"
icons="$prefix/share/icons/hicolor"

cd "$root"
pnpm install --frozen-lockfile
pnpm --filter @mocha/desktop tauri build --no-bundle

install -Dm755 "$app/target/release/mocha" "$prefix/bin/mocha"
install -Dm644 "$root/packages/mcp/dist/mocha-mcp.js" "$prefix/lib/mocha/mcp/mocha-mcp.js"
install -Dm644 "$app/icons/32x32.png" "$icons/32x32/apps/mocha.png"
install -Dm644 "$app/icons/128x128.png" "$icons/128x128/apps/mocha.png"
install -Dm644 "$app/icons/128x128@2x.png" "$icons/256x256/apps/mocha.png"
sed "s#__BIN__#$prefix/bin/mocha#" "$root/deploy/mocha.desktop" > "$prefix/share/applications/mocha.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true

echo "mocha instalado em $prefix/bin/mocha"
