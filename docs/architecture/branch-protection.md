# Branch Protection, Human-Gated PR Review & Release Governance

This document specifies the exact GitHub Branch Protection / Ruleset configuration, contributor pull-request review policy, SemVer release runbook, and optional signing secrets inventory for **PlokPlok**.

---

## 1. Branching Model (Guarded Gitflow)

| Branch | Purpose | Allowed Incoming Sources | Direct Pushes |
|---|---|---|---|
| `main` | Stable, production-ready releases only | Pull requests from `development` (or urgent `hotfix/*`) | **Blocked** |
| `development` | Primary integration branch for ongoing work and pre-release testing | Pull requests from `feature/*`, `fix/*`, `refactor/*` | **Blocked** |
| `feature/<short-name>` | New features or enhancements | Branched from `development` | Contributor-owned |
| `fix/<short-name>` | Bug fixes | Branched from `development` | Contributor-owned |
| `hotfix/<short-name>` | Urgent production fixes | Branched from `main`, merged back to `main` and `development` | Maintainer-owned |

---

## 2. Human-Gated Merge Policy

**Passing automated CI checks is necessary, but never sufficient for merging.**

Every pull request targeting `development` or `main` requires:
1. All required GitHub Actions CI status checks passing with zero warnings and zero test failures.
2. Personal code review and manual testing (including visual verification for UI or clock-skin changes) by the project maintainer.
3. Explicit maintainer approval before merge. Automated auto-merge bots and self-bypass workflows are explicitly prohibited.

---

## 3. Required GitHub Branch Protection / Ruleset Settings

Configure the following rules in GitHub under **Settings -> Rules -> Rulesets** (or classic **Settings -> Branches -> Branch protection rules**).

### 3.1 `main` (Production Branch)
- **Require a pull request before merging:** Enabled
  - Required approving reviews: **1** (repository maintainer / owner)
  - Dismiss stale pull request approvals when new commits are pushed: **Enabled**
  - Require review from Code Owners: **Enabled** (when `.github/CODEOWNERS` is configured)
  - Require conversation resolution before merging: **Enabled**
- **Require status checks to pass before merging:** Enabled
  - Require branches to be up to date before merging: **Enabled**
  - Required status checks (must match `.github/workflows/ci.yml` job names verbatim):
    - `Lint & Format`
    - `Test & Build (windows-latest)`
    - `Test & Build (ubuntu-latest)`
    - `Test & Build (macos-15-intel)`
    - `Packaging Smoke Check (windows-latest)`
    - `Packaging Smoke Check (ubuntu-latest)`
    - `Packaging Smoke Check (macos-15-intel)`
- **Block force pushes:** Enabled
- **Restrict deletions:** Enabled
- **Restrict direct pushes (including administrators):** Enabled (use a short-lived break-glass override only for documented emergencies).

### 3.2 `development` (Integration Branch)
- **Require a pull request before merging:** Enabled
  - Required approving reviews: **1** (project maintainer)
  - Dismiss stale pull request approvals when new commits are pushed: **Enabled**
  - Require conversation resolution before merging: **Enabled**
- **Require status checks to pass before merging:** Enabled
  - Require branches to be up to date before merging: **Enabled**
  - Required status checks (identical set to `main`):
    - `Lint & Format`
    - `Test & Build (windows-latest)`
    - `Test & Build (ubuntu-latest)`
    - `Test & Build (macos-15-intel)`
    - `Packaging Smoke Check (windows-latest)`
    - `Packaging Smoke Check (ubuntu-latest)`
    - `Packaging Smoke Check (macos-15-intel)`
- **Block force pushes:** Enabled
- **Restrict deletions:** Enabled

---

## 4. SemVer Release & Development Build Separation

PlokPlok follows **Semantic Versioning (`MAJOR.MINOR.PATCH`)** with strict separation between stable releases, pre-releases, and development builds:

| Channel | Trigger | GitHub Release Behavior | Website Sync (`P5-S3`) |
|---|---|---|---|
| **Stable Release** | Push tag `vX.Y.Z` on `main` (e.g., `v1.0.0`) | Published with `prerelease: false`, marked as `Latest` | Automatically promoted on download website |
| **Pre-Release** | Push tag `vX.Y.Z-alpha.N`, `-beta.N`, or `-rc.N` | Published with `prerelease: true`, `Latest` unchanged | Excluded from stable default download |
| **Development Build** | Manual `workflow_dispatch` on `.github/workflows/release.yml` (e.g., on `development`) | Uploaded as workflow artifacts only; **never** creates a GitHub Release | Never affects public website downloads |

### Canonical Release Artifacts
Every `v*` release produces the following verified assets plus `SHA256SUMS.txt`:
- `PlokPlok-<version>-windows-x64-setup.exe` (Windows x64 branded NSIS installer)
- `PlokPlok-<version>-macos-universal.dmg` (macOS Apple Silicon + Intel branded disk image)
- `PlokPlok-<version>-macos-universal.pkg` (macOS Apple Silicon + Intel installer package)
- `PlokPlok-<version>-linux-x86_64.AppImage` (Linux portable AppImage)
- `plokplok_<version>_amd64.deb` (Debian/Ubuntu package)
- `SHA256SUMS.txt` (and optional `SHA256SUMS.txt.asc` when GPG signing is configured)

### Step-by-Step Maintainer Release Runbook
1. Verify all planned features on `development` pass CI and manual testing.
2. Bump `[workspace.package].version` in root `Cargo.toml` (and update `Cargo.lock` via `cargo check --workspace`) in a release-prep PR into `development`.
3. Open a pull request from `development` into `main`, verify all 7 required CI checks pass, manually test, and merge to `main`.
4. Tag the exact release commit on `main` matching `Cargo.toml` (`git tag -a vX.Y.Z -m "Release vX.Y.Z" && git push origin vX.Y.Z`).
5. `.github/workflows/release.yml` validates that `vX.Y.Z` matches `Cargo.toml`, builds and packages all OS installers, generates `SHA256SUMS.txt`, and publishes the GitHub Release.
6. Verify downloaded installers and `SHA256SUMS.txt` on the published release page.

---

## 5. Optional Code-Signing & Notarization Secrets

v1 open-source releases ship unsigned cleanly when no signing secrets are configured. If signing certificates are provisioned later, add the following repository/environment secrets in GitHub (**Settings -> Secrets and variables -> Actions**) without modifying workflow YAML:

| Platform | Secret Name | Purpose |
|---|---|---|
| Windows | `WINDOWS_CERT_PFX_BASE64` | Base64-encoded Authenticode `.pfx` code-signing certificate |
| Windows | `WINDOWS_CERT_PASSWORD` | Password for the Windows `.pfx` certificate |
| macOS | `APPLE_CERTIFICATE_P12_BASE64` | Base64-encoded Developer ID Application / Installer `.p12` certificate |
| macOS | `APPLE_CERTIFICATE_PASSWORD` | Password for the macOS `.p12` certificate |
| macOS | `APPLE_SIGNING_IDENTITY` | `Developer ID Application: ...` signing identity string for `.saver`, `.app`, and `.dmg` |
| macOS | `APPLE_INSTALLER_IDENTITY` | `Developer ID Installer: ...` signing identity string for `.pkg` |
| macOS | `APPLE_ID` | Apple ID email for `xcrun notarytool` notarization |
| macOS | `APPLE_APP_SPECIFIC_PASSWORD` | App-specific password for Apple notarization |
| macOS | `APPLE_TEAM_ID` | 10-character Apple Developer Team ID |
| Checksums | `GPG_PRIVATE_KEY` | ASCII-armored GPG private key for detached `SHA256SUMS.txt.asc` signature |
| Checksums | `GPG_PASSPHRASE` | Optional passphrase for `GPG_PRIVATE_KEY` |

All temporary certificate files and ephemeral keychains/GNUPG directories created during signing are deleted unconditionally in `if: always()` cleanup steps.
