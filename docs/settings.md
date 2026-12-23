---
title: Settings
section: User guide
order: 7
icon: settings
summary: Set import defaults, choose a browser, and adjust appearance.
description: Open Settings from the sidebar. Choices save immediately, and text fields save after a pause, when you leave the field, or when you press Enter.
---

## Default apps

Open **Default apps** in the sidebar to change what opens files, folders and links for your Linux account. Twck reads the desktop launchers registered with GIO. This includes system packages, user launchers and Flatpaks exported to your desktop. A standalone executable needs a desktop launcher to appear.

Scroll past the common categories to browse all file types and links. Search covers the full list and stays visible as you scroll. Going back or saving a default keeps your search and scroll position.

1. Choose a category, such as **Web browser** or **File manager**, or search for a single type such as `image/png` or `x-scheme-handler/https`. If a category says **Varies by type**, open it to see which choices the change will replace.
2. Search by app name or desktop ID. Suggested apps advertise support for every type in the group. Other installed apps may ignore a file or link they cannot open.
3. Choose **Set default**. If the desktop already uses the app as a fallback, **Always use** saves an explicit preference. Use the refresh button to pick up newly installed apps or changes made elsewhere.

The browser selection applies to HTTP, HTTPS, HTML and XHTML. [Web apps](web-apps.html) keep their separate browser setting. For a Linux program or AppImage added with an older Twck version, save its library entry again to regenerate the launcher with file and link forwarding.

**Terminal** lists launchers in the `TerminalEmulator` category. Twck checks the selection with `xdg-terminal-exec` when installed. Other programs, custom keyboard shortcuts and shell variables may choose their own terminal.

Twck writes file and link choices to your [XDG defaults](https://specifications.freedesktop.org/mime-apps-spec/latest/file.html) in `~/.config/mimeapps.list`. It also updates matching overrides in your active desktop’s user configuration. The [terminal preference](https://github.com/Vladimir-csp/xdg-terminal-exec) goes in `~/.config/xdg-terminals.list` or an existing desktop-specific list. If you set `XDG_CONFIG_HOME`, it replaces `~/.config` in these paths.

### Environment variables

Some programs use a command from the environment instead of the desktop default. Open the corresponding category and select a variable next to **Desktop default**.

| Category | Variables |
| --- | --- |
| Web browser | `$BROWSER` |
| File manager | `$EXPLORER` |
| Terminal | `$TERMINAL` |
| Text editor | `$EDITOR` and `$VISUAL` |

**This session** shows what Twck inherited when it started. The command field shows the saved Twck override. Type a command such as `zed --wait`, or select **Use command** beside an installed app to fill the field. Review the arguments and choose **Save override**. The desktop default stays independent.

Twck saves overrides to `~/.config/environment.d/99-twck.conf` under your XDG configuration directory. **Remove Twck override** deletes only that variable from Twck’s file, so an earlier setting can take effect again. Sign out and back in to start a new session. [Systemd user services](https://www.freedesktop.org/software/systemd/man/latest/environment.d.html) read these settings. Running processes keep their environment, and shell startup files or a desktop session can supply different values.

Twck shows a warning when a saved command differs from the value it inherited. If the warning persists after signing back in, check your login profile and desktop settings for a second definition. Twck does not read or edit those files.

If your systemd user manager stays running between logins, run `systemctl --user daemon-reload` to [reload environment generators](https://www.freedesktop.org/software/systemd/man/latest/systemd.environment-generator.html) before signing out. Sessions started outside systemd may need to import the environment separately.

## App defaults

| Section | Setting |
| --- | --- |
| General | **Icons directory** controls where newly managed icons go. Leave it empty to use Twck’s data directory. |
| AppImages | **Move directory** starts at `~/Applications`. Choose **Keep in place** or **Move on import** as the default. You can change it for each import. |
| Web apps | **Browser executable** sets one browser for all [web apps](web-apps.html). The initial path is `/usr/bin/helium`. |
| Executables | **Default working directory** applies to Linux programs without a per-app override. Leave it empty to use the executable’s folder. |
| Updates | Check the installed version, [get updates](installation.html#update-twck), or opt into prereleases. |

## Appearance

Type into the font picker to filter the available families. Choose **System font** to reset it. Adjust the font size and **Corner radius** for panels and controls. Set the radius to `0` for square corners.

Select a palette swatch to change saturation, brightness, hue, and opacity. The format menu accepts HEX, RGB, or HSV. Use the copy button for a hex value.

Changes appear as you pick a color. **Cancel** restores the previous color. **Use color** saves it and switches to **Local colors**. Choose **Follow theme** to return to a [synced palette](theme-sync.html).

## Library layout

Drag the sidebar edge to resize it. Drag past the labels to collapse it to icons, or use <kbd>Ctrl</kbd> + <kbd>B</kbd>. Twck remembers the sidebar state and your list or grid preference.

## Edit the configuration

The default path is `~/.config/tw-appmanager/config.toml`. See the [complete configuration](https://github.com/twdoor/twck/blob/main/config/config.toml) for the available keys. Edit values in their existing sections to avoid duplicate TOML tables.

- `[appearance.typography]` controls the font family, font size, and heading size.
- `[appearance.layout]` sets content width, page padding, icon size, and spacing.
- `[appearance.borders]` sets separate control and card radii. Use `width` for the card focus outline and `window_width` for an inset window border.

Twck reloads appearance changes while it’s open. If a change can’t load, it keeps the last working appearance.
