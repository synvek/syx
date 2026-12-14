# macOS Release Signing + Notarization

GitHub Release downloads set `com.apple.quarantine`. Unsigned `bin/syx` is
blocked by Gatekeeper (“Apple could not verify…”). Ad-hoc signing
(`codesign -s -`) is **not** enough.

The Release workflow signs `sdk-stage/syx/bin/syx` with a **Developer ID
Application** certificate, submits a zip to Apple notarization (`notarytool`),
then packs `syx-sdk-*-macos-aarch64.tar.gz`.

**Stapling is skipped** for the bare CLI Mach-O: Apple only staples `.app` /
`.pkg` / `.dmg` / `.xip`. After status `Accepted`, Gatekeeper looks up the
ticket online on first launch (Error 73 from `stapler staple bin/syx` is
expected and must not fail the job).

## Maintainer setup (once)

1. **Certificate** — [Apple Developer → Certificates](https://developer.apple.com/account/resources/certificates/list)
   create **Developer ID Application**, export `.p12` with a password.
2. **API key** — [App Store Connect → Users and Access → Integrations →
   Team Keys](https://appstoreconnect.apple.com/access/integrations/api)
   create a key with at least **Developer** access; download `AuthKey_XXX.p8`
   (once). Note **Key ID**, **Issuer ID**, and your **Team ID**.
3. **GitHub secrets** (repo or org) used by
   [`.github/workflows/release.yml`](../.github/workflows/release.yml):

| Secret | Value |
|--------|--------|
| `APPLE_DEVELOPER_ID_P12_BASE64` | `base64 -i developer-id.p12 \| pbcopy` (no newlines) |
| `APPLE_DEVELOPER_ID_P12_PASSWORD` | `.p12` export password |
| `APPLE_CODESIGN_IDENTITY` | Exact string from `security find-identity -v -p codesigning` (e.g. `Developer ID Application: Name (TEAMID)`) |
| `APPLE_TEAM_ID` | 10-character Team ID |
| `APPLE_API_KEY_ID` | API Key ID |
| `APPLE_API_ISSUER_ID` | Issuer UUID |
| `APPLE_API_PRIVATE_KEY` | Full `.p8` PEM text **or** base64 of that file |

Missing any secret on the macOS job → **hard fail** (no silent unsigned ship).

## Local dry-run

After exporting the same env vars locally:

```bash
# Build or unpack a CLI binary, then:
bash scripts/macos_sign_and_notarize.sh /path/to/syx
codesign -dv --verbose=4 /path/to/syx
spctl --assess --type exec -vv /path/to/syx
```

Entitlements live in [`packaging/macos/syx.entitlements`](../packaging/macos/syx.entitlements)
(JIT / unsigned executable memory / disable library validation for host plugins).

## Verify a published SDK

```bash
tar -xzf syx-sdk-*-macos-aarch64.tar.gz
# Do NOT strip quarantine before testing Gatekeeper:
# xattr -d com.apple.quarantine syx/bin/syx   # troubleshooting only
./syx/bin/syx --version
codesign -dv --verbose=4 syx/bin/syx
# stapler validate will fail on bare CLI (not supported) — ignore Error 73
```

Confirm notarization by submission id (from CI logs) if needed:

```bash
xcrun notarytool info <submission-id> --key … --key-id … --issuer …
```

## Out of scope

- macOS x86_64 Release matrix (currently disabled)
- Notarizing user binaries from `syx build --native` (needs the user’s cert)
- Windows Authenticode
