# Code Signing Strategy

**Status**: Draft · **Cluster**: C11 · **Priority**: P2  
**Last Updated**: 2026-07-07

## Context

Desktop builds of Grapheon must be signed to:

1. Prevent tampering (supply-chain integrity)
2. Pass OS security checks (Gatekeeper on macOS, SmartScreen on Windows)
3. Enable auto-updates (signature verification)

## Decision

### macOS

- Use Apple Developer ID Application certificate (notarization included)
- Sign via `codesign` in CI (GitHub Actions macOS runner)
- Notarize via `xcrun notarytool`
- Certificate stored as base64-encoded GitHub secret (`MACOS_CERT_P12`)
- Profile stored as `MACOS_NOTARY_PROFILE`

### Windows

- Use a Code Signing certificate from DigiCert or Sectigo
- Sign via `signtool.exe` in CI
- Certificate stored as base64-encoded GitHub secret (`WINDOWS_CERT_PFX`)
- Timestamp with RFC 3161 (`http://timestamp.digicert.com`)

### Linux

- No binary signing (community convention).
- Package signatures via `dpkg-sig` / `rpm-sign` for `.deb` / `.rpm` distributions (future).

### Tauri Integration

- `tauri.conf.json > bundle > macOS > signingIdentity`
- `tauri.conf.json > bundle > windows > certificateThumbprint`
- Signing happens as part of `npm run tauri build` pipeline.

## Key Management

| Key                       | Location                         | Rotation                   |
| ------------------------- | -------------------------------- | -------------------------- |
| Apple Developer ID cert   | GitHub secret + YubiKey (backup) | Annual                     |
| Windows code signing cert | GitHub secret + YubiKey (backup) | Annual                     |
| Tauri updater private key | `~/.grapheon/updater-key.pem`    | Per-release if compromised |

## Open Items

- [ ] Provision Apple Developer ID certificate
- [ ] Provision Windows code signing certificate
- [ ] Configure GitHub Actions signing workflow
- [ ] Verify notarization in CI
- [ ] Document key recovery procedure
