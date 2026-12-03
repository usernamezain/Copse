## Downloads

| Package | File | Notes |
| --- | --- | --- |
| Windows Installer (NSIS) | `Copse-Setup.exe` | Recommended for most users |
| Windows Installer (MSI) | `Copse-x64.msi` | Enterprise / per-machine deployment |
| Portable Archive | `Copse-Portable.zip` | No install; data still stored in `%APPDATA%\Copse` |
| SHA256 Checksums | `checksums.txt` | Verify download integrity |

### SHA256 Checksums

```text
__CHECKSUMS__
```

> **Unsigned Build Notice**: This release is not code-signed yet. Windows SmartScreen may show *"Windows protected your PC"*. Click **More info** → **Run anyway**, and verify the file hash against `checksums.txt`:
> ```powershell
> Get-FileHash -Algorithm SHA256 .\Copse-Setup.exe
> ```
