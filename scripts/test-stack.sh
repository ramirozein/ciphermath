#!/usr/bin/env bash
# Exercise the production site, health check and download routes.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
export TRUSTED_PROXY_IP='' FRONTEND_HOST=127.0.0.1 PORT=31982
cleanup() {
  if [[ -n ${proxy:-} ]]; then kill "$proxy" 2>/dev/null || true; fi
  wait || true
  rm -rf -- "$tmp"
}
trap cleanup EXIT
site="http://127.0.0.1:$PORT"
bun web/server.ts >"$tmp/site.log" 2>&1 &
proxy=$!
for _ in {1..50}; do
  if curl -fs "$site/up" >/dev/null; then break; fi
  sleep 0.1
done
curl -fsS "$site/up" | grep -q 'Application up'
curl -fsS "$site/" >"$tmp/home"
grep -q '<title>Ciphermath' "$tmp/home"
curl -fsS "$site/tools/hash" >"$tmp/tool"
grep -q 'Hash Generator' "$tmp/tool"
curl -fsS "$site/downloads" >"$tmp/downloads"
grep -q 'Coming soon' "$tmp/downloads"
for file in public/_astro/*.wasm; do
  test -s "$file"
  curl -fsSI "$site/${file#public/}" | grep -qi 'Content-Type: application/wasm'
done
curl -fsS -D "$tmp/range" -H 'Range: bytes=0-3' "$site/${file#public/}" >"$tmp/magic"
grep -Eq '^HTTP/[^ ]+ 206' "$tmp/range"
head -c 4 "$file" | cmp - "$tmp/magic"
for worker in public/_astro/worker-*.js; do
  curl -fsSI "$site/${worker#public/}" | grep -Fiq "connect-src 'none'"
done
curl -sSI "$site/home?keep=1" | grep -Fiq 'location: /?keep=1'
test "$(curl -sS -o /dev/null -w '%{http_code}' "$site/unknown")" = 404
test "$(curl -sS -o /dev/null -w '%{http_code}' "$site/api/tools")" = 404
test "$(curl -sS -o /dev/null -w '%{http_code}' -X POST "$site/api/tools/hash")" = 404
test "$(curl -sS -o /dev/null -w '%{http_code}' -X POST "$site/up")" = 405
if [[ -f releases/manifest.json ]]; then
  curl -fsS "$site/releases/manifest.json" | cmp - releases/manifest.json
  for file in releases/*/*; do
    curl -fsSI "$site/$file" >/dev/null
  done
fi
echo "Static site, health check, downloads and retired API routes passed."
