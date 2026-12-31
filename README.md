# Mooring

A boat moors at a dock and returns to the same spot, which is what your windows do when you redock.

Mooring is a free, open-source app for **Windows and macOS** that puts your windows back where they were when you plug your laptop into a dock or unplug it. On Windows it also puts desktop icons back in the order you left them.

> **Status: early releases (v0.1).** It has been tested on real docking setups on Windows and macOS. Help is very welcome; see [Contributing](#contributing).

[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20me%20a%20coffee-support%20Mooring-FFDD00?logo=buymeacoffee&logoColor=black)](https://buymeacoffee.com/obly)

<p align="center">
  <img src="docs/images/demo-mac.gif" width="49%" alt="Animation on macOS: a laptop docked to a monitor, its windows moving to the laptop screen when undocked and back to the monitor when redocked">
  <img src="docs/images/demo-windows.gif" width="49%" alt="The same animation on Windows: windows move to the laptop when undocked and Mooring puts them back on the monitor when redocked">
</p>
<p align="center"><sub>macOS (left) and Windows (right)</sub></p>

## The problem

When you undock a laptop, the OS piles every window onto the laptop screen. When you dock again, they stay there, and you drag them back by hand. Windows 11 and macOS both try to put windows back, but it doesn't always work, especially with a different dock, port or mix of screens.

## What Mooring does

- Runs in the system tray (Windows) or menu bar (macOS).
- Every few seconds, saves the position, size and state (normal, maximized or minimized) of every app window, filed under the current set of screens. Each display setup gets its own saved layout, such as "desk with two monitors", "laptop only" or "meeting room TV".
- When screens are added or removed, it stops saving, waits for them to settle, and moves every window back to where it was the last time you used that setup. Apps you open in the next half hour go back to their saved spot too.
- Puts windows back in front-to-back order too, and handles windows on other virtual desktops and Spaces (see [Known limits](#known-limits)).
- On Windows, it also saves and restores desktop icon positions.
- Lets you **lock** a layout so the automatic saving won't change it.
- Keeps itself up to date. It checks for a new version when it starts and once a day, and you can check any time from Settings or the tray menu. Updates install only when you click **Install and Restart**.
- Keeps your data to yourself. Everything stays on your computer, and window titles are only saved in scrambled form. See [Privacy](#privacy).
- Installs with a normal installer or a package manager. On Windows you can install just for yourself (no admin rights) or for everyone (admin). It adds a Start menu entry and a desktop shortcut, and runs at startup. Startup can be turned off at any time.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/settings-dark.png">
    <img src="docs/images/settings-light.png" width="420" alt="Mooring's Settings window: Restore Windows Now and Save Current Layout buttons, switches for automatic restore, undock restore, desktop icons and run at startup, and a list of saved layouts for three display setups">
  </picture>
</p>

## Roadmap

- [ ] **Wallpapers:** keep each screen's own picture through redocks and reboots ([#4](https://github.com/OBL-Y/Mooring/issues/4)).
- [ ] **Linux** support, X11 first ([#17](https://github.com/OBL-Y/Mooring/issues/17)).

Want to help with one of these, or test it? Say so on the issue.

## Install

Download the installer for your system from the [latest release](https://github.com/OBL-Y/Mooring/releases/latest). See the [code signing policy](#code-signing-policy) for how releases are built and signed.

Or install with a package manager:

**Windows:**

```bash
winget install OBL-Y.Mooring
```

**macOS** (Homebrew tap; `brew trust` is needed because the tap isn't part of Homebrew itself):

```bash
brew tap obl-y/mooring
```

```bash
brew trust obl-y/mooring
```

```bash
brew install --cask obl-y/mooring/mooring
```

### Windows

1. Run `Mooring_x.y.z_x64-setup.exe`. The installer isn't code-signed yet, so SmartScreen may warn you: click **More info › Run anyway**.
2. If Windows asks whether to let the installer make changes, choose **Yes** to get a choice between **Only for me** (installs to `%LOCALAPPDATA%\Programs\Mooring`) and **Anyone who uses this computer** (installs to `C:\Program Files\Mooring`). If you choose **No**, or your account isn't an administrator, that page is skipped and Mooring installs just for you, with no admin rights needed. To install for everyone from a standard account, right-click the installer › **Run as administrator**.
3. On the last page, leave **Create desktop shortcut** ticked if you want one.

For a silent install, run the installer with `/S`.

To restore desktop icons, right-click the desktop › View and turn off **Auto arrange icons**. Otherwise Windows rearranges them itself.

### macOS

Needs macOS 13 (Ventura) or later.

1. Open `Mooring_x.y.z_universal.dmg` and drag Mooring to Applications.
2. Open Mooring. Until builds are notarized, macOS will say it can't check the app. Go to **System Settings › Privacy & Security**, scroll down, and click **Open Anyway**. You only need to do this once.
3. When asked, turn Mooring on under **System Settings › Privacy & Security › Accessibility**. Moving other apps' windows isn't possible without this.
4. Mooring sets itself to open at login, and macOS shows a notification saying a login item was added. If you've turned it off in **System Settings › General › Login Items & Extensions**, Mooring's Settings shows **macOS needs your OK** with a button that takes you there; turn Mooring on under **Allow in the Background**.

Mooring lives in the menu bar as an anchor icon. Closing its window doesn't quit it; use **Quit Mooring** from the icon's menu. If you can't see the icon, check **System Settings › Menu Bar**, and on MacBooks with a notch, make room by ⌘-dragging other icons out of the menu bar.

### Settings

Open Settings from the tray or menu bar icon, or launch Mooring again (for example from the desktop icon).

| Setting | Default | What it does |
| --- | --- | --- |
| Restore automatically | On | Put windows back when screens change. |
| Also restore when undocking | On | Also restore the laptop-only layout when screens are removed. |
| Restore stacking order | On (Windows), Off (macOS) | Also put back which window was in front of which. On a Mac each app comes forward briefly, so the screen may flicker. |
| Place apps opened later | On | For 30 minutes after a restore, put windows of apps you open in their saved spot (once each). |
| Restore desktop icons | On | Windows only. |
| Run at startup / Open at login | On | Start Mooring quietly when you sign in. |
| Wait before restoring | 3 s | Increase it if your dock is slow to wake its screens. |
| Check for updates automatically | On | Look for a new version at start-up and once a day. Mooring tells you when one is ready; it never installs without asking. |

### Known limits

- Layouts you haven't used for six months are forgotten. **Lock** a layout to keep it for good.
- macOS doesn't let apps place desktop icons, so the icon option only exists on Windows.
- Full-screen macOS windows have their own Space, so Mooring leaves them alone.
- Windows on other virtual desktops (Windows) are restored in place on their own desktop. Mooring can't move windows from one desktop to another: Windows only lets apps do that with their own windows.
- On macOS, Mooring can only reach windows on the Space you're looking at. Windows on other Spaces keep their saved spot and are put back when you switch to that Space within 30 minutes of a restore (with **Place apps opened later** on). Moving windows between Spaces isn't possible without turning off System Integrity Protection.
- On Windows, windows of apps running as administrator can't be moved unless Mooring also runs as administrator.
- A window that was closed and reopened gets its old spot back only if its app and title (or its app) match what was saved.
- Updates come from full releases only. Beta (pre-release) builds don't update themselves; install the next beta by hand.
- Mac builds are signed with Mooring's own certificate, not yet an Apple Developer ID. macOS keeps Accessibility access across updates, but the first install needs **Open Anyway**.

## How it works

Mooring is a [Tauri 2](https://v2.tauri.app) app: a Rust back end, a small HTML/JS Settings window, and the system's own web view. That keeps installers to a few MB.

1. **Watch the screens.** Once a second, Mooring reads the list of connected screens and builds a fingerprint from each screen's hardware id and position. Each fingerprint is one "display setup".
2. **Save.** While the setup is unchanged, it saves every app window's position, size and state every 5 seconds. Windows are only written to disk when something actually moved.
3. **Notice a change.** When the fingerprint changes, saving stops immediately, so the windows the OS just shuffled don't overwrite the good layout.
4. **Restore.** After a short wait for the screens to settle, it matches saved windows to open windows: by window id first, then by app and title, then by app. (Titles are only ever saved as scrambled fingerprints.) It moves each one, waits a moment, and retries any that didn't land.

How each OS does it:

| | Windows | macOS |
| --- | --- | --- |
| Screens | `EnumDisplayMonitors`, with EDID-based ids from `EnumDisplayDevices` | `CGGetActiveDisplayList` |
| Reading and moving windows | `EnumWindows`, `GetWindowPlacement`, `SetWindowPlacement` | Accessibility API (`AXUIElement`), plus one undocumented but long-stable call for window ids |
| Desktop icons | The desktop's `IFolderView` (shell COM) | Not possible |
| Run at login | Per-user `Run` registry key | LaunchAgent in `~/Library/LaunchAgents`, with its approval checked through `SMAppService` |
| Installer | NSIS (per-user or per-machine) | DMG |

### Project layout

```
src-tauri/
  src/
    lib.rs             App start-up, tray menu, commands used by the Settings window
    engine.rs          Watch / save / restore loop
    late.rs            Placing windows of apps opened after a restore
    model.rs           Data types, display fingerprint, window matching (+ unit tests)
    store.rs           Saved layouts (layouts.json)
    files.rs           Safe reading and writing of Mooring's JSON files
    titles.rs          Scrambles window titles before they're saved
    settings.rs        Settings (settings.json)
    login.rs           Starting at sign-in
    updater.rs         Checking for and installing updates
    diagnostics.rs     Export Diagnostics
    platform/
      windows.rs       Win32 + desktop icons
      macos.rs         CoreGraphics + Accessibility
  tauri.conf.json      App and installer configuration
  windows/hooks.nsh    Extra Windows installer/uninstaller steps
  deny.toml            What the weekly dependency check looks at
ui/                    Settings window (plain HTML, CSS, JS, no build step)
scripts/make-icon.swift  Draws the app and tray icons
scripts/screenshot.swift Renders the Settings screenshots in docs/images
scripts/update-links.py  Points a release's update file at normal download links
scripts/winget-manifests.sh, homebrew-cask.sh  Package manager files for a release (see packaging/README.md)
.github/workflows/     CI (tests on both OSes), Release (builds installers), Publish (winget and
                       Homebrew) and Audit (known vulnerabilities in dependencies)
```

## Contributing

Bug reports, testing on your own dock setup, and pull requests are all welcome. The fastest way to help right now is to try Mooring with your own dock and open an issue with what happened. Questions, ideas and setups you've tested go in [Discussions](https://github.com/OBL-Y/Mooring/discussions).

[CONTRIBUTING.md](CONTRIBUTING.md) explains what to put in a bug report, how to set up the tools, run Mooring from source, and check your change before opening a pull request.

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md). To report a security problem, see [SECURITY.md](SECURITY.md) rather than opening an issue.

## Support Mooring

Mooring is free and always will be. If it saves you dragging windows around every morning, you can say thanks with a coffee. It helps cover the time spent testing on real docks and, one day, the cost of an Apple Developer ID.

<a href="https://buymeacoffee.com/obly"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="50"></a>

Reporting bugs, testing on your own setup and spreading the word help just as much.

## Releasing

For maintainers:

1. Update the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
2. Commit and push to `main`, then tag and push: `git tag v0.1.0 && git push origin v0.1.0`. A tag on a commit that isn't on `main` is refused.
3. On the **Actions** tab, open the Release run and approve it (**Review deployments** › **release**). The signing keys can't be used until you do, so check that the tag is one you made.
4. The **Release** workflow builds the Windows installer and a universal macOS DMG and attaches them to a **draft** release.
5. Download and test both installers, then publish the release. That offers the update to everyone, updates the Homebrew tap, and opens a pull request for winget.

For test builds, use a tag with a suffix, such as `v0.1.0-beta.1`. These are published straight away as a **pre-release**, so testers can download the installers without signing in.

### Updates

Every release includes signed update files and a `latest.json`. The app checks `https://github.com/OBL-Y/Mooring/releases/latest/download/latest.json`, which GitHub points at the newest **published, non-pre-release** release. So publishing a release is what sends the update to everyone, and drafts and betas never do. The app only offers an update when that release's version number is higher than its own, so bump the version for every release.

All signing keys are secrets of the `release` environment (**Settings › Environments › release**), not of the repository.

The update files are signed with a private key that must be set as the secret `TAURI_SIGNING_PRIVATE_KEY` (with `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has a password). Without it, the Release workflow fails. The matching public key is in `src-tauri/tauri.conf.json`. Keep a backup of the private key somewhere safe: if it's lost, existing installs can't be updated and people have to reinstall by hand.

Mac builds are signed with Mooring's own self-signed certificate ("Mooring Code Signing"), from the secrets `MAC_SIGNING_CERTIFICATE` (the `.p12` file, base64-encoded) and `MAC_SIGNING_CERTIFICATE_PASSWORD`. Because every build carries the same signature, macOS keeps Mooring's Accessibility and login-item approval when it updates. Keep a backup of the certificate: a new one means everyone has to allow Accessibility again once. Without it, the Release workflow fails.

To sign and notarize with an Apple Developer ID instead (which also removes the **Open Anyway** step), add these secrets: `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` and `APPLE_TEAM_ID`. For Windows signing, see the [Tauri Windows signing guide](https://v2.tauri.app/distribute/sign/windows/).

## Privacy

Mooring collects no personal data: no analytics, no tracking, no accounts. Its layouts, settings and logs stay on your computer, and its only network connection is the update check to this project's GitHub Releases, which you can turn off. The details are in the [privacy policy](PRIVACY.md).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Windows** installers will be signed through SignPath Foundation, starting with the first release after the project's approval. Until then they're unsigned, so SmartScreen may warn about them.
- **macOS** builds are signed with the project's own certificate ("Mooring Code Signing"), not an Apple one, so the first install needs **Open Anyway**; see [Releasing](#releasing).
- **Updates** on both systems are signed with the project's own key, and Mooring refuses any update that isn't.

How releases are made:

- Every release is built by GitHub Actions ([release.yml](.github/workflows/release.yml)) from a tag in this repository. Nothing is built or signed on a personal computer.
- Every release build waits for an approver (below) before it can use the signing keys.
- Only code merged into `main` is released. Changes from anyone outside the team arrive as pull requests and are reviewed before merging.

Team roles:

- **Committers and reviewers:** [OBL-Y](https://github.com/OBL-Y)
- **Approvers** (who approve each signing request): [OBL-Y](https://github.com/OBL-Y)

Mooring's [privacy policy](PRIVACY.md) explains the one network connection it makes (the update check) and what stays on your computer.

## License

[MIT](LICENSE) © 2026 OBL-Y
