---
title: Troubleshooting
section: Reference
order: 12
icon: help
description: Fix common problems with the installer, desktop integration, and app launches.
---

## Command not found

If Twck appears in the application menu but your terminal can’t find it, check the installed file directly.

```sh
"$HOME/.local/bin/twck" --version
```

If that works, add the following line to `~/.bashrc` for Bash or `~/.zshrc` for Zsh and open a new terminal. It also makes your per-app commands available.

```sh
export PATH="$HOME/.local/bin:$PATH"
```

If the file is missing, [run the installer](installation.html) or use your portable AppImage’s path instead.

## Twck is missing from Open With

Make sure `desktop-file-utils` and `shared-mime-info` are installed. Run `twck install-desktop` as your regular user and reopen the file manager. Try an AppImage or a file ending in `.x86_64`.

For an executable with a different filename, select it directly in **Add app → Linux program**. Twck checks the file header, so renaming a script to `.x86_64` won’t make it a compatible program.

## A launcher stopped working

Run `twck list` and check the target in the last column. If you moved an app, update the path in its editor. If you moved Twck itself, run `install-desktop` with the new Twck executable. You can run `twck launch` followed by the entry ID to see errors in a terminal.

## A web app won’t open

Check **Settings → Web apps → Browser executable**. The initial path is `/usr/bin/helium`. Change it to an installed browser with `--app` support, then try the [web app](web-apps.html) again.

## The AppImage or file picker won’t open

Launch the AppImage from a terminal to see any errors. Check that the file is executable and your system supports FUSE and Vulkan. For a missing file picker, check that your desktop portal has a file chooser backend.

## Updates are unavailable

Check that `curl` is installed and that you can reach [GitHub Releases](https://github.com/twdoor/twck/releases). In-app replacement needs a Twck AppImage, write access to its directory, and a release with a checksum. For source builds, [rebuild and reinstall](installation.html#build-from-source).
