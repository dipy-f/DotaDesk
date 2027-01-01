> **1.0.7 Beta 1**: separate Windows 10 compatibility preview. Stable 1.0.6 remains the default. Read the beta release notes before testing.

# DotaDesk

A Windows desktop customization app based on Smooth 0.7.1, extended with desktop widgets, six clock designs, wallpaper-aware theme selection, animated notifications, and signed update manifests.

## Download

Download `DotaDesk-v1.0.6.zip` from [Releases](https://github.com/dipy-f/DotaDesk/releases/latest). Extract it into a folder and run DotaDesk.exe. The official signed update channel is built into DotaDesk 1.0.2+, so a separate channel file is optional. The first version is a release candidate; Windows may display a warning because the executable is not Authenticode-signed. Do not disable your security protections.

## Source and license

DotaDesk includes and modifies Smooth, licensed GPL-3.0-only. Upstream copyright and attribution are retained; see [UPSTREAM-README.md](UPSTREAM-README.md) and [LICENSE](LICENSE). The corresponding source archive is also provided with each release. This is an independent derivative, not an official Smooth release. See BUILD-DOTADESK.txt for build instructions.

Updates use signed manifests with an embedded public key; no private signing material is included. A new version is checked automatically and installation is user initiated.

## Uninstall DotaDesk or Smooth

Download [DotaDesk-Uninstaller.exe](https://github.com/dipy-f/DotaDesk/releases/latest/download/DotaDesk-Uninstaller.exe) and choose the exact installed or portable copies to remove. It restores the Windows taskbar and retains personal data. See [the uninstaller guide and source](tools/uninstaller/README.md).
## Older copies not receiving updates
Run [DotaDesk-Fix-Updates.exe](https://github.com/dipy-f/DotaDesk/releases/latest/download/DotaDesk-Fix-Updates.exe) once for raw 1.0.0/1.0.1 copies missing the channel, or download the latest version once. Automatic checks respect Settings > About. Version 1.0.4 checks after five seconds and every two minutes.
