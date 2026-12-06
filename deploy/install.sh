#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
prefix="$HOME/.local"
app="$root/apps/desktop/src-tauri"
icons="$prefix/share/icons/hicolor"

cd "$root"
pnpm install --frozen-lockfile
pnpm build

install -Dm755 "$app/target/release/mocha" "$prefix/bin/mocha"
install -Dm644 "$root/packages/mcp/dist/mocha-mcp.js" "$prefix/lib/mocha/mcp/mocha-mcp.js"
install -Dm644 "$app/icons/32x32.png" "$icons/32x32/apps/mocha.png"
install -Dm644 "$app/icons/128x128.png" "$icons/128x128/apps/mocha.png"
install -Dm644 "$app/icons/128x128@2x.png" "$icons/256x256/apps/mocha.png"
sed "s#__BIN__#$prefix/bin/mocha#" "$root/deploy/mocha.desktop" > "$prefix/share/applications/mocha.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true

echo "mocha instalado em $prefix/bin/mocha"

# Extensao do navegador e a ponte (host de native messaging) que ela usa para
# escrever no vault. O navegador roda o host com um PATH qualquer, entao o
# caminho do node vai fixo no executavel.
if ! node_bin="$(command -v node)"; then
  echo "node nao encontrado: extensao do navegador nao instalada"
  exit 0
fi
pnpm --filter @mocha/extension build
ext="$root/apps/extension/dist"
host="$prefix/lib/mocha/extension"
install -Dm644 "$ext/host/mocha-host.js" "$host/mocha-host.js"
printf '#!/bin/sh\nexec "%s" "%s/mocha-host.js" "$@"\n' "$node_bin" "$host" > "$host/mocha-host"
chmod 755 "$host/mocha-host"
rm -rf "$prefix/share/mocha/extension"
mkdir -p "$prefix/share/mocha"
cp -r "$ext/extension" "$prefix/share/mocha/extension"
install -Dm644 "$ext/mocha.xpi" "$prefix/share/mocha/mocha.xpi"

registered=()
register() { # $1: pasta de manifestos do navegador, $2: chromium|firefox
  mkdir -p "$1"
  sed "s#__PATH__#$host/mocha-host#" "$ext/host/$2.json" > "$1/app.mocha.extension.json"
  registered+=("$1")
}
config="${XDG_CONFIG_HOME:-$HOME/.config}"
for browser in google-chrome chromium BraveSoftware/Brave-Browser vivaldi microsoft-edge; do
  [ -d "$config/$browser" ] && register "$config/$browser/NativeMessagingHosts" chromium
done
# Firefox e Zen procuram em ~/.mozilla mesmo com o perfil em ~/.config; criar
# a pasta nao muda onde o Firefox guarda o perfil.
for gecko in "$config/mozilla" "$HOME/.mozilla" "$config/zen" "$HOME/.zen"; do
  if [ -d "$gecko" ]; then
    register "$HOME/.mozilla/native-messaging-hosts" firefox
    break
  fi
done

echo "extensao em $prefix/share/mocha (pasta para Chrome e afins, mocha.xpi para Zen e Firefox)"
if [ ${#registered[@]} -gt 0 ]; then
  printf 'ponte registrada em %s\n' "${registered[@]}"
else
  echo "nenhum navegador conhecido encontrado: ponte nao registrada"
fi
