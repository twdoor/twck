---
title: Troubleshooting
section: Reference
order: 13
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

## A default app or environment override didn’t apply

Desktop file and link changes take effect immediately, though running applications may cache their previous choice until restarted. Terminal preferences in **Default apps** require `xdg-terminal-exec` or a program that reads `xdg-terminals.list`.

Environment variable overrides (`$BROWSER`, `$TERMINAL`, `$EXPLORER`, `$EDITOR`, `$VISUAL`) are saved to `~/.config/environment.d/99-twck.conf` and apply to systemd user services at the next sign-in. If your systemd user manager stays running between logins (lingering enabled), run `systemctl --user daemon-reload` before signing out. If a mismatch warning persists after signing back in, check your shell startup files and compositor settings for another definition.

## Updates are unavailable

Check that `curl` is installed and that you can reach [GitHub Releases](https://github.com/twdoor/twck/releases). In-app replacement needs a Twck AppImage, write access to its directory, and a release with a checksum. For source builds, [rebuild and reinstall](installation.html#build-from-source).
