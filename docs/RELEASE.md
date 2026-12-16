# Releasing Kritzel

As of 2026-12-17: the pipeline is in place (`.github/workflows/release.yml`, `tools/release/`) and
0.1.0 is prepared, not tagged yet. There has been no run on GitHub so far. It follows JFPainter's
pipeline, which follows JFNetworker's (releases since 19 November 2026).

## Goal

A tag `vX.Y.Z` on `main` is all it takes: GitHub Actions builds every package from exactly that
commit, signs it where there are keys, smoke-tests it and creates a **draft** release on GitHub.
The draft is reviewed and published by hand.

Principles:

- **Build and sign in CI**, not locally: every release comes from a clean runner with
  `Cargo.lock` and belongs to one commit and one log.
- **Nothing leaves on its own**: the keys are secrets of the GitHub environment `release`, which
  waits for an approval; the release stays a draft until it is published.
- **Every file can be checked**: `SHA256SUMS` (GPG-signed once there is a key) and a provenance
  attestation by GitHub (`gh attestation verify FILE --repo JFLibrary/Kritzel`), also for the
  unsigned setup.

## What a release contains

| File | System | Style | Signature |
|---|---|---|---|
| `Kritzel_Setup.exe` | Windows 10/11 x64 | all four, picked in the setup | none yet (no certificate) |
| `Kritzel-X.Y.Z-universal.dmg` | macOS 13+, Apple silicon and Intel | macOS | Developer ID, notarized, ticket stapled (with the secrets) |
| `kritzel_X.Y.Z_amd64.deb` | Debian, Ubuntu | all four, debconf asks (default KDE) | through `SHA256SUMS` |
| `kritzel-X.Y.Z-1.x86_64.rpm` | Fedora, openSUSE | all four as alternatives (default KDE) | through `SHA256SUMS` (cargo-jflib does not sign RPMs) |
| `Kritzel-X.Y.Z-kde-x86_64.AppImage` | Linux x64 | KDE | GPG (`appimagetool --sign` format) once there is a key |
| `Kritzel-X.Y.Z-x86_64.flatpak` | Linux x64 with Flatpak (runtime `org.freedesktop.Platform//26.08`) | KDE (`default_linux`) | GPG in the bundle once there is a key; no updates |
| `SHA256SUMS` (`SHA256SUMS.asc`) | | | GPG once there is a key |

Styles and formats are those decided for JFPainter on 2026-12-05: the setup, the `.deb` and the RPM
carry all four styles of `PACKAGE`; of the formats that make one file per style, the AppImage and
the Flatpak take KDE and the dmg takes the macOS style.

Not in a release (yet): the browser version and MSIX.

## The procedure

1. **Prepare** (on `main`): write `CHANGELOG.md` under `[Unreleased]`, then
   `python tools/release/release.py prepare X.Y.Z` (it turns that into `## [X.Y.Z] - DATE` and raises
   the version in `PACKAGE`, `Cargo.toml` and `Cargo.lock`); the full tests on Windows and Linux as
   for every push (`cargo jflib test`, `python tools/linux_test.py`).
2. **Dry run**: GitHub › Actions › Release › *Run workflow* on `main`. It does everything below
   except the draft; the packages and the notes are its artifact `release-dry-run`.
3. **Tag** `vX.Y.Z` and push it.
4. **`.github/workflows/release.yml`** (on tags `v*`):
   - `check`: `release.py check vX.Y.Z`: the tag, `PACKAGE`, `Cargo.toml`, `Cargo.lock` and a
     section in `CHANGELOG.md` agree.
   - `windows` (windows-latest): `cargo jflib package --formats setup`.
   - `linux` (ubuntu-latest): `rpm`, `flatpak-builder` and the runtime of `PACKAGE`
     `flatpak_runtime=`, then `cargo jflib package --formats deb,appimage,rpm,flatpak`.
   - `macos` (macos-latest, Apple silicon): `cargo jflib package --formats dmg --styles macos` with
     `jfgui_MAC_IDENTITY` and `jfgui_MAC_NOTARY` when the secrets are there.
   - **Smoke test of every package** (`tools/release/smoke.uis`, headless: the installed program
     opens `tests/fixtures/small.png`, reads a pixel, paints over it, erases it with the transparent
     color, undoes both and opens a dialog): the setup in the installer's test mode
     (`ASMINST_SHELL_DIR`, `tools/release/inst.uis`, `--dir`: no registry, no Start menu), then
     uninstalled, the folder must be empty (Windows); the `.deb` installed with apt and every
     style's program run, the AppImage with `--appimage-extract-and-run`, the RPM in containers
     with Fedora 44 (every style) and openSUSE Tumbleweed, the Flatpak bundle in its sandbox
     (Linux); the `.dmg` mounted, `spctl -a` must say "source=Notarized Developer ID" when it is
     notarized, the program native and under Rosetta (macOS).
   - **The licence texts** of the fonts and the Rust crates must be in every package.
   - `publish`: `SHA256SUMS` (+ GPG signature), `actions/attest-build-provenance` for every file,
     a draft on GitHub with the CHANGELOG section (`release.py notes`: download table, the note
     about the unsigned setup and SmartScreen, checksum and attestation).
5. **Review and publish** the draft on GitHub.

## Keys (secrets of the environment `release`)

| Secret | For | From |
|---|---|---|
| `MAC_CERT_P12`, `MAC_CERT_PASSWORD` | Developer ID Application, base64 | the same as JFNetworker's (Team 6RBCBNA6DJ) |
| `NOTARY_KEY_P8`, `NOTARY_KEY_ID`, `NOTARY_ISSUER` | `notarytool` with an API key | the same as JFNetworker's |
| `GPG_SIGNING_KEY`, `GPG_PASSPHRASE` | AppImage, Flatpak, `SHA256SUMS` | optional; a release subkey (main key offline) |

Without them the workflow builds everything unsigned (the dmg ad hoc) and says so in the logs and
in the release notes.

## What is set up once

1. **Environment** `release` (GitHub › Kritzel › Settings › Environments): a *required reviewer*,
   deployment branches and tags limited to `main` and `v*`. The first run creates the environment
   without this protection, so make it before entering secrets.
2. **Secrets** in it: the five Apple secrets of JFNetworker's environment (GitHub does not show
   secrets again, so they are entered once more). Optional: the GPG subkey.

Only the owner enters keys and passwords.

## Gaps

| | Gap | State |
|---|---|---|
| 1 | cargo-jflib 0.2.2 left the licence texts out of the macOS `.app` | fixed in JFLib after 0.2.2; the macOS job installs cargo-jflib from that commit (`CARGO_JFLIB_MAC`) until the next release of the JFLib crates |
| 2 | The Windows setup is not signed | as JFNetworker and JFPainter: a cloud signing service later |
| 3 | No RPM signature, no apt/dnf/Flatpak repository: no updates through the package manager | as JFNetworker |
| 4 | Kritzel does not show its version anywhere (no "About" dialog) and does not look for updates | open |
| 5 | The packages register no file types ("Open with") | open: `filetypes=` in `PACKAGE`, as JFPainter has it |
| 6 | The `.deb` names `nobody@localhost` as maintainer | as JFNetworker: `maintainer=` in `PACKAGE` when there is an address for it |

## Trial runs

### Local (2026-12-17)

- Windows: `cargo jflib package --formats setup,deb,appimage --styles winui,kde`, 12 minutes. The
  setup in the installer's test mode with `inst.uis`, `smoke.uis` passed, the licence texts there,
  uninstalled without a rest.
- Linux (WSL, Ubuntu 24.04, without a display): the KDE AppImage (4.4 MB) and both programs of the
  `.deb` passed `smoke.uis`; the licence check finds the texts in both and ends with an error when
  they are missing.
- macOS (Mac mini M2, macOS 27.2): all 20 test scripts and `tests/agent.py`, a real window;
  `cargo jflib package --formats dmg --styles macos` with JFLib's fixed cargo-jflib in 4 minutes:
  6.5 MB for both processors, ad hoc signature valid, licence texts there, `smoke.uis` passed
  natively. The Intel part was not run there (no Rosetta).
- `smoke.uis` passes in all four styles; with a wrong color value it ends with exit code 1.
- Not tried locally: the RPM, the Flatpak, notarization, `publish`.
