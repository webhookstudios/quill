# Releasing Quill

1. On a branch, bump the version with `cargo xtask version set 0.2.0`, then open and
   merge a pull request into `main` (the one source of truth is
   `[workspace.package] version`; the app shows it in `--version` and About, with the commit from
   `QUILL_BUILD_SHA`).
2. Tag `v<version>` and push (`git tag v0.18.1 && git push origin v0.18.1`), or trigger a dry run manually via **Actions › Release › Run workflow**. `.github/workflows/release.yml` builds:

| Platform | Artifacts | Signing |
|---|---|---|
| macOS | universal `Quill.app` in a `.dmg`, universal CLI zip | Developer ID + notarization when `APPLE_*` secrets are set (ad-hoc locally/without secrets) |
| Windows | x64 `.msi` (dual-scope: per-user by default, needs no admin rights; "Everyone on this computer" installs per machine) + portable `.zip` | Azure Trusted Signing when `AZURE_*` secrets are set (unsigned locally/without secrets) |
| Linux | x86_64 `.AppImage` (+ `.zsync`), `.deb`, `.rpm`, `.tar.gz` | checksums |
| Web | `quill-web-<version>.zip` (static site: `index.html`, wasm, glue) | none |

3. Tag runs draft a GitHub Release `Quill v<version>` with `SHA256SUMS.txt`; review and publish it.

Local packaging: `packaging/macos/package.sh --arch universal`, `packaging/windows/package.ps1 -Arch x64`,
`packaging/linux/package.sh` (then `packaging/linux/flatpak-bundle.sh` for the Flatpak), `packaging/web/package.sh`.

Manual workflow dispatch defaults `dry_run` to `true`, building and uploading workflow artifacts without creating a GitHub Release.
