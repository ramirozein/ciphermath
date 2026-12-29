#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../app"
if [[ -z ${MAC_CERT:-} ]]; then
    unset MAC_SIGN_IDENTITY
    ./gradlew :shared:jvmTest :desktopApp:packageDmg
    exit
fi
: "${MAC_SIGN_IDENTITY:?Missing Developer ID identity}"
: "${MAC_PASSWORD:?Missing macOS signing certificate password}"
: "${APPLE_ID:?Missing Apple ID}" "${APPLE_TEAM:?Missing Apple team}" "${APPLE_PASSWORD:?Missing notarization password}"
keychain="$RUNNER_TEMP/build.keychain-db"
certificate="$RUNNER_TEMP/developer.p12"
password=$(openssl rand -hex 24)
security create-keychain -p "$password" "$keychain"
trap 'rm -f -- "$certificate"; security delete-keychain "$keychain"' EXIT
security unlock-keychain -p "$password" "$keychain"
security list-keychains -d user -s "$keychain" "$HOME/Library/Keychains/login.keychain-db"
(umask 077; printf '%s' "$MAC_CERT" | base64 -D > "$certificate")
security import "$certificate" -k "$keychain" -P "$MAC_PASSWORD" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain"
./gradlew :shared:jvmTest :desktopApp:packageDmg
mkdir -p ../out
file="../out/ciphermath-$VERSION-$SYSTEM.dmg"
cp desktopApp/build/compose/binaries/main/dmg/*.dmg "$file"
xcrun notarytool submit "$file" --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM" --password "$APPLE_PASSWORD" --wait
xcrun stapler staple "$file"
xcrun stapler validate "$file"
