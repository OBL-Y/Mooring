# Package managers

Mooring is published to **winget** (Windows) and to its own **Homebrew tap**
(macOS). Both pull the installers from a GitHub release, so they need the repo
to be public and a published (not pre-release) version.

Both are set up. The **Publish to package managers** workflow
(`.github/workflows/publish.yml`) sends every new release to both on its own,
using the repository secrets `WINGET_TOKEN` and `HOMEBREW_TAP_TOKEN`. Each half
does nothing if its secret is missing. The setup steps are kept here in case
they're needed again.

## winget

Package ID: `OBL-Y.Mooring`. People install it with:

```
winget install OBL-Y.Mooring
```

Accepted into winget on 28 December 2026
([pull request](https://github.com/microsoft/winget-pkgs/pull/470801)). Each new
version still gets Microsoft's automatic checks and a reviewer, so it can reach
winget later than everywhere else.

**Changing the listing.** The automation carries the previous version's details
forward and only updates the version, link and checksum. To change anything else
(description, links, tags), edit `scripts/winget-manifests.sh`, run it for the
release, and put its files in the pull request.

**How the first version was submitted (by hand).** The automation can only update
a package that's already in
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), so the first
one is a pull request:

1. Publish the release, e.g. `v0.1.0`.
2. Write the manifests: `scripts/winget-manifests.sh v0.1.0`. They land in
   `packaging/out/manifests/o/OBL-Y/Mooring/0.1.0/`.
3. Optional, on Windows: `winget validate packaging\out\manifests\o\OBL-Y\Mooring\0.1.0`
   and `winget install --manifest packaging\out\manifests\o\OBL-Y\Mooring\0.1.0`.
4. Fork `microsoft/winget-pkgs` to the OBL-Y account, copy the `manifests`
   folder into the fork, and open a pull request. Microsoft's checks and a
   reviewer handle it from there. A first submission can wait weeks for a reviewer.

**The token for later versions:**

1. Create a classic personal access token with the `public_repo` scope.
2. Add it to this repo as the secret `WINGET_TOKEN`.

With it, publishing a release opens the winget pull request from the OBL-Y fork.

## Homebrew

Tap: [OBL-Y/homebrew-mooring](https://github.com/OBL-Y/homebrew-mooring).
People install it with:

```bash
brew tap obl-y/mooring
```

```bash
brew trust obl-y/mooring
```

```bash
brew install --cask obl-y/mooring/mooring
```

Homebrew only loads casks from taps you've trusted, which is what `brew trust` does.

Homebrew's main cask collection only accepts apps notarized by Apple, which
needs a paid Apple Developer ID; hence our own tap. The cask tells people
about the one-time **Open Anyway** step.

**Set up the tap (once):**

1. Create a public repo `OBL-Y/homebrew-mooring` with a short README.
2. Write the cask into it: `scripts/homebrew-cask.sh v0.1.0 ../homebrew-mooring`,
   then commit and push.
3. Create a fine-grained personal access token with **Contents: read and
   write** on `OBL-Y/homebrew-mooring` only.
4. Add it to this repo as the secret `HOMEBREW_TAP_TOKEN`.

From then on, publishing a release updates the cask's version and checksum.
The cask has `auto_updates true`, because Mooring updates itself; `brew upgrade`
leaves it to the app.

## Trying a release by hand

Run the workflow from the **Actions** tab (**Publish to package managers ›
Run workflow**) with a tag, for example to resend a release after setting up a
token.
