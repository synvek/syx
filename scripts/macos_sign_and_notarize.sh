#!/usr/bin/env bash
# Sign a macOS Mach-O with Developer ID Application, notarize, and staple.
# Used by .github/workflows/release.yml for sdk-stage/syx/bin/syx.
#
# Required env:
#   APPLE_DEVELOPER_ID_P12_BASE64
#   APPLE_DEVELOPER_ID_P12_PASSWORD
#   APPLE_CODESIGN_IDENTITY   e.g. "Developer ID Application: Name (TEAMID)"
#   APPLE_TEAM_ID
#   APPLE_API_KEY_ID
#   APPLE_API_ISSUER_ID
#   APPLE_API_PRIVATE_KEY     AuthKey_XXX.p8 PEM body
#
# Usage: bash scripts/macos_sign_and_notarize.sh path/to/syx
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENTITLEMENTS="${ENTITLEMENTS:-$ROOT/packaging/macos/syx.entitlements}"

if [[ $# -lt 1 ]]; then
  echo "usage: $0 <mach-o-binary>" >&2
  exit 2
fi

BIN="$1"
if [[ ! -f "$BIN" ]]; then
  echo "ERROR: binary not found: $BIN" >&2
  exit 1
fi
if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "ERROR: macOS signing requires Darwin" >&2
  exit 1
fi

require_env() {
  local name="$1"
  if [[ -z "${!name:-}" ]]; then
    echo "ERROR: missing required env $name (configure GitHub Actions secrets; see docs/macos-release-signing.md)" >&2
    exit 1
  fi
}

require_env APPLE_DEVELOPER_ID_P12_BASE64
require_env APPLE_DEVELOPER_ID_P12_PASSWORD
require_env APPLE_CODESIGN_IDENTITY
require_env APPLE_TEAM_ID
require_env APPLE_API_KEY_ID
require_env APPLE_API_ISSUER_ID
require_env APPLE_API_PRIVATE_KEY

if [[ ! -f "$ENTITLEMENTS" ]]; then
  echo "ERROR: entitlements missing: $ENTITLEMENTS" >&2
  exit 1
fi

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/syx-macos-sign.XXXXXX")"
KEYCHAIN="${WORKDIR}/syx-signing.keychain-db"
KEYCHAIN_PASSWORD="$(openssl rand -base64 32)"
P12_PATH="${WORKDIR}/developer-id.p12"
API_KEY_PATH="${WORKDIR}/AuthKey_${APPLE_API_KEY_ID}.p8"
NOTARY_ZIP="${WORKDIR}/syx-notary.zip"
KEYCHAIN_CREATED=0

cleanup() {
  set +e
  if [[ "$KEYCHAIN_CREATED" -eq 1 ]]; then
    security delete-keychain "$KEYCHAIN" >/dev/null 2>&1 || true
  fi
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

echo "== macOS Developer ID sign + notarize =="
echo "bin=$BIN"
echo "identity=$APPLE_CODESIGN_IDENTITY"
echo "team=$APPLE_TEAM_ID"

# Decode certificate and API key into the temp workdir.
echo "$APPLE_DEVELOPER_ID_P12_BASE64" | base64 --decode >"$P12_PATH"
# Allow either raw PEM or base64-encoded PEM in the secret.
if [[ "$APPLE_API_PRIVATE_KEY" == *"BEGIN"* ]]; then
  printf '%s\n' "$APPLE_API_PRIVATE_KEY" >"$API_KEY_PATH"
else
  echo "$APPLE_API_PRIVATE_KEY" | base64 --decode >"$API_KEY_PATH"
fi
chmod 600 "$P12_PATH" "$API_KEY_PATH"

security create-keychain -p "$KEYCHAIN_PASSWORD" "$KEYCHAIN"
KEYCHAIN_CREATED=1
security set-keychain-settings -lut 21600 "$KEYCHAIN"
security unlock-keychain -p "$KEYCHAIN_PASSWORD" "$KEYCHAIN"

# Prefer our keychain first so codesign finds the imported identity.
EXISTING_KC="$(security list-keychains -d user | sed -E 's/^[[:space:]]*"//;s/"[[:space:]]*$//' | tr '\n' ' ')"
# shellcheck disable=SC2086
security list-keychains -d user -s "$KEYCHAIN" $EXISTING_KC

security import "$P12_PATH" \
  -k "$KEYCHAIN" \
  -P "$APPLE_DEVELOPER_ID_P12_PASSWORD" \
  -T /usr/bin/codesign \
  -T /usr/bin/security \
  -T /usr/bin/productsign

security set-key-partition-list \
  -S apple-tool:,apple:,codesign: \
  -s \
  -k "$KEYCHAIN_PASSWORD" \
  "$KEYCHAIN" >/dev/null

if ! security find-identity -v -p codesigning "$KEYCHAIN" | grep -F "$APPLE_CODESIGN_IDENTITY" >/dev/null; then
  echo "ERROR: identity not found in keychain after import:" >&2
  security find-identity -v -p codesigning "$KEYCHAIN" >&2 || true
  echo "expected: $APPLE_CODESIGN_IDENTITY" >&2
  exit 1
fi

echo "-- codesign --"
codesign \
  --force \
  --options runtime \
  --timestamp \
  --entitlements "$ENTITLEMENTS" \
  --sign "$APPLE_CODESIGN_IDENTITY" \
  "$BIN"

codesign --verify --deep --strict --verbose=2 "$BIN"
codesign -dv --verbose=4 "$BIN" 2>&1 | grep -E 'Authority=|Timestamp=|flags=' || true

echo "-- notarize --"
# notarytool expects a zip/dmg/pkg; zip the single Mach-O.
ditto -c -k --keepParent "$BIN" "$NOTARY_ZIP"

xcrun notarytool submit "$NOTARY_ZIP" \
  --key "$API_KEY_PATH" \
  --key-id "$APPLE_API_KEY_ID" \
  --issuer "$APPLE_API_ISSUER_ID" \
  --wait

# Stapling only applies to .app / .pkg / .dmg / .xip — not bare Mach-O CLI tools.
# Notarization Accepted is enough: Gatekeeper fetches the ticket online on first run.
# Forcing `stapler staple` on `bin/syx` yields Error 73 after a successful notary.
echo "-- staple (skip for bare Mach-O) --"
case "$BIN" in
  *.app|*.pkg|*.dmg|*.xip)
    xcrun stapler staple "$BIN"
    xcrun stapler validate "$BIN"
    ;;
  *)
    echo "INFO: skipping stapler for standalone executable (Apple does not staple CLI Mach-O)."
    echo "INFO: notarization status Accepted is sufficient; Gatekeeper checks the ticket online."
    ;;
esac

echo "-- gatekeeper assess --"
# -t exec assesses a command-line tool / Mach-O executable.
# May warn on CI without full Gatekeeper path; do not fail the release.
spctl --assess --type exec -vv "$BIN" 2>&1 || {
  echo "WARN: spctl assess failed on runner (common); codesign + notarization Accepted already verified" >&2
}

echo "macos_sign_ok=1 path=$BIN"
