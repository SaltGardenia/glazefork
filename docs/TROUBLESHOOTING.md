# Windows troubleshooting

GlazeFork release builds are **unsigned**. Windows SmartScreen and UAC treat
them as untrusted, and elevated or UIAccess-protected windows are out of reach
unless the WM runs with matching privileges. This page covers the common
symptoms and the supported recovery paths. It does not change the application.

## SmartScreen or "Windows protected your PC"

Release assets are built from this repository but are not Authenticode-signed.
SmartScreen therefore shows a prompt on first launch.

Verify the download before choosing **More info → Run anyway**:

```powershell
Get-FileHash .\glazefork-v<version>-portable-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

The hash and file name must match the release's `SHA256SUMS.txt`. If you have
GitHub CLI, the build provenance attestation is checked with:

```powershell
gh attestation verify .\glazefork-v<version>-portable-x64.zip --repo zgndia/glazefork
```

Only bypass SmartScreen for a file whose hash or attestation matches. Do not
disable SmartScreen or Defender for the whole machine.

## Elevated windows are not tiled

Windows blocks a lower-privilege process from moving, hiding, or hooking a
higher-privilege window (UIPI). When GlazeFork runs as a normal user:

- elevated windows, such as an admin terminal or a service UI, are skipped by
  tiling and `grab_and_move`;
- UIAccess windows (for example the on-screen keyboard or some security tools)
  are skipped even when GlazeFork runs elevated.

This is a Windows security boundary, not a bug. Choose one of these options:

1. **Run GlazeFork as administrator.** It can then manage elevated windows that
   are not UIAccess-protected. The trade-off is that the WM itself runs with
   full administrator rights.
2. **Build and sign with UIAccess.** This lets the WM reach UIAccess windows
   without running the whole process elevated.

### Building with UIAccess

The `ui_access` feature sets `uiAccess="true"` in the executable manifest. An
unsigned binary with that flag will not launch, so sign it first and keep the
signed binary in a secure location such as `%ProgramFiles%\GlazeFork`.

```powershell
cargo +nightly build --release -p wm --features ui_access --bin glazefork
cargo +nightly build --release -p wm-watcher -p wm-cli --bin glazefork-watcher --bin glazefork-cli
```

For local testing only, a self-signed code-signing certificate is enough on the
machine that trusts it. The exact certificate policy is outside this
repository; this is a sketch, not a production signing guide:

```powershell
$cert = New-SelfSignedCertificate -Type CodeSigningCert `
  -Subject "CN=GlazeFork Local Test" -CertStoreLocation Cert:\CurrentUser\My
Export-PfxCertificate -Cert $cert -FilePath .\glazefork-local.pfx `
  -Password (ConvertTo-SecureString "<password>" -AsPlainText -Force)

# signtool.exe comes with the Windows SDK.
signtool sign /fd SHA256 /f .\glazefork-local.pfx /p "<password>" `
  .\target\release\glazefork.exe
```

Trust the certificate on the test machine (for example by importing it into
`Cert:\LocalMachine\Root`), copy the signed binaries to
`%ProgramFiles%\GlazeFork`, and launch the copy there. A self-signed binary is
for your own machine; other machines do not trust it.

## Windows stay hidden, or GlazeFork exits unexpectedly

GlazeFork journals windows it cloaked and runs `glazefork-watcher.exe` beside
the main binary. The watcher uncloaks those windows when the WM connection
drops unexpectedly.

- Keep `glazefork-watcher.exe` in the same folder as `glazefork.exe` (the
  portable ZIP includes both).
- Prefer a clean exit before upgrading: `glazefork command wm-exit`.
- If the WM crashed, start `glazefork.exe` again. On startup it recovers
  windows recorded in `cloaked_windows.json` before populating the new state.
- Check the error log at `%USERPROFILE%\.glazefork\errors.log` (or the legacy
  `%USERPROFILE%\.glzr\glazewm\errors.log` if that data directory is in use).
  Launching from a terminal also shows stdout/stderr messages.
- `cloaked_windows.json` in the same data directory is the recovery journal.
  Do not delete or hand-edit it while windows are still hidden; back it up
  first if you need to inspect it.

## Startup fails after a config change

Run with an explicit config to isolate a broken file:

```powershell
glazefork --config $env:USERPROFILE\.glazefork\config.yaml
```

If the app starts with a known-good config but not yours, compare against
`resources/assets/sample-config.yaml` and the `config.yaml` in the release
package. Keep a backup before moving a bad config aside; the WM writes a
starter config only when none exists.

## Still stuck?

Open an issue with the GlazeFork version, Windows version, the steps that led to
the problem, and the relevant lines from `errors.log` (redact personal paths
and window titles first):
<https://github.com/zgndia/glazefork/issues>
