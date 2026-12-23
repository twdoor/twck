---
title: Files & backups
section: Reference
order: 12
icon: folder
description: Find your library, back up your settings, and reconnect launchers after moving Twck.
---

## File locations

Twck uses the directory name `tw-appmanager` so existing TW App Manager libraries stay in place. These are the default locations for your account.

| Path | Contents |
| --- | --- |
| `~/.config/tw-appmanager/config.toml` | Settings, appearance, includes, and view preferences |
| `~/.config/tw-appmanager/apps.toml` | Library entries and launch options |
| `~/.local/share/applications/` | Desktop launchers and the Twck menu entry |
| `~/.local/share/tw-appmanager/icons/` | Managed icons, unless you chose a custom directory |
| `~/.local/share/tw-appmanager/gear-lever-launchers/` | Original desktop files from Gear Lever |
| `~/Applications/` | AppImages you chose to move to the default folder |
| `~/.local/bin/` | Installed Twck executable and per-app terminal commands |
| `~/.config/mimeapps.list` | XDG default file and link associations edited by [Default apps](default-apps.html) |
| `~/.config/xdg-terminals.list` | Default terminal preference for `xdg-terminal-exec` |
| `~/.config/environment.d/99-twck.conf` | Managed `$BROWSER`, `$TERMINAL`, `$EXPLORER`, `$EDITOR`, and `$VISUAL` overrides |

If you set `XDG_CONFIG_HOME` or `XDG_DATA_HOME`, substitute those directories for `~/.config` and `~/.local/share` respectively.

## Back up a library

Close Twck and copy the `tw-appmanager` folders under both your config and data directories. Include any external theme files, custom icon directories, and the actual AppImages and Linux programs. The catalog records their paths, so you need separate copies of the files.

When upgrading from older `settings.toml` and `appearance.toml` files, Twck migrates them to `config.toml` and saves the originals with a `.bak` suffix.

## Restore launchers

Restore the files to their original paths and install Twck on the destination system. Run the following to recreate desktop launchers and terminal commands, then check the recorded paths.

```sh
twck install-desktop
twck list
```

If a program’s path has changed, open its entry in Twck, choose the new file, and select **Save changes**.
