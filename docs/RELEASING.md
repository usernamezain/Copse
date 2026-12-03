# Releasing Copse

1. Ensure you are on `main` with a clean working tree.
2. Run `pnpm release patch` (or `minor` / `major`).
3. The script bumps `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, updates `CHANGELOG.md`, commits `chore(release): vX.Y.Z`, creates tag `vX.Y.Z`, and pushes.
4. GitHub Actions (`release.yml`) verifies the tag, builds NSIS, MSI, and Portable zip, generates `checksums.txt`, uploads stable-named copies to a draft release, verifies all `README.md` download links, and publishes the release.
5. For prereleases (e.g. `v1.2.0-beta.1`), push the tag manually; CI publishes it as a prerelease without marking it `latest`.

> Note: Winget publishing is currently commented out in `release.yml` because winget requires a first manual submission to `microsoft/winget-pkgs`.
