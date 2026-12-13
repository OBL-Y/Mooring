# Privacy policy

Mooring doesn't collect, send or sell any personal data. It has no analytics, no tracking, no accounts and no servers of its own.

## What stays on your computer

Mooring keeps everything it needs locally, in your user folder:

- **Saved layouts** (`layouts.json`): for each display setup, the position, size and state of your app windows, along with each window's app name and window type. Window titles can be private, so Mooring keeps only a scrambled fingerprint of each one, enough to recognise the same window again. The fingerprint can't be turned back into the title. On Windows, the names and positions of your desktop icons are saved too. Layouts you haven't used for six months are forgotten, unless you've locked them.
- **Settings** (`settings.json`).
- **Title key** (`title-key`): a random number used to scramble window titles. It's never included in Export Diagnostics.
- **Logs**: what Mooring did and when, for troubleshooting.

| | Windows | macOS |
| --- | --- | --- |
| Layouts and settings | `%APPDATA%\io.github.obl-y.mooring` | `~/Library/Application Support/io.github.obl-y.mooring` |
| Logs | `%LOCALAPPDATA%\io.github.obl-y.mooring\logs` | `~/Library/Logs/io.github.obl-y.mooring` |

None of this leaves your computer unless you send it to someone yourself. Uninstalling Mooring and deleting these folders removes it all.

**Export Diagnostics** puts the logs, layouts and settings, plus your OS version and display setup, into a zip in your Downloads folder. It's only shared if you attach it somewhere, for example to a bug report. It lists the apps you had open, but leaves out window titles, desktop file names and your home folder's path.

## The one network connection: updates

To check for a new version, Mooring downloads a small file (`latest.json`) from this project's GitHub Releases. It does this when it starts and then once a day. If you click **Install and Restart**, it downloads the new version from GitHub too.

These requests go only to GitHub. Like any website, GitHub sees your IP address and basic request details, under the [GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement). Mooring sends nothing about you, your windows or your settings with them.

To stop the automatic checks, turn off **Check for updates automatically** in Mooring's Settings.

## Permissions

- **macOS Accessibility:** used only to read and move other apps' windows.
- **Start at login:** Mooring adds a login item (macOS) or a startup entry (Windows) so it runs when you sign in. You can turn it off in Settings.

## Third parties

Mooring is built with open-source components, including [Tauri](https://tauri.app). None of them send data anywhere. Downloads and updates are hosted by [GitHub](https://github.com). Releases are signed while they're being built, which involves no data about users.

## Changes and contact

If this policy changes, the change will be in this file's history and mentioned in the release notes. Questions: open a [discussion](https://github.com/OBL-Y/Mooring/discussions) or email mooringdock@proton.me.
