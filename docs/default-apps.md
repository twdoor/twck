---
title: Default apps
section: User guide
order: 6
icon: defaults
summary: Set desktop defaults and session environment overrides in one place.
description: Choose default apps for files, folders, links, and your terminal, and manage user environment variables from one place.
---

## Pick default apps

Open **Default apps** in the sidebar to choose what opens files, folders, links, and terminals for your Linux account. Twck reads every desktop launcher registered with GIO—including system packages, user launchers, and Flatpaks exported to your desktop, not only apps added in Twck. A standalone executable needs a desktop launcher to appear.

1. Choose a category such as **Web browser**, **File manager**, **Terminal**, **Email**, **Text editor**, or a media player. If a category shows **Varies by type**, open it to see which existing defaults the change will replace.
2. Search by app name or desktop ID. **Suggested apps** advertise support for every type in the group; other installed apps may ignore files or links they cannot open.
3. Choose **Set default**. If the desktop already uses that app as a fallback, **Always use** saves an explicit preference. Use the refresh button to pick up newly installed apps or changes made outside Twck.

The browser choice applies to HTTP, HTTPS, HTML, and XHTML. [Web apps](web-apps.html) keep their own browser setting under **Settings → Web apps**. For a Linux program or AppImage added with an older Twck version, save its library entry again to regenerate its launcher with file and link forwarding (`%U`).

## File types and links

Scroll past the common categories to browse every registered MIME type and URL scheme. The list loads associations on demand as you scroll, and search stays pinned at the top so you can jump straight to a single type such as `image/png`, `application/pdf`, or `x-scheme-handler/https`.

Press <kbd>Ctrl</kbd> + <kbd>F</kbd> to focus search, <kbd>Page Up</kbd> or <kbd>Page Down</kbd> to scroll a page at a time, and <kbd>Esc</kbd> to return from the app picker while keeping your search and scroll position.

## Terminal emulators

**Terminal** lists installed launchers that declare the `TerminalEmulator` category. Twck writes your choice to the [XDG terminal list](https://github.com/Vladimir-csp/xdg-terminal-exec) and verifies it with `xdg-terminal-exec` when installed.

Programs with their own terminal setting, desktop shortcuts, or shell scripts may read `$TERMINAL` instead—manage that from the **$TERMINAL** tab inside the Terminal picker.

## Environment variables

Some programs, scripts, and compositor shortcuts check environment variables instead of desktop MIME defaults. Open the matching category and select a variable tab beside **Desktop default**.

| Category | Variables |
| --- | --- |
| Web browser | `$BROWSER` |
| File manager | `$EXPLORER` |
| Terminal | `$TERMINAL` |
| Text editor | `$EDITOR` and `$VISUAL` |

**This session** shows the value Twck inherited when it started. The command field shows Twck’s saved override. Type a command and any flags (such as `zed --wait`), or choose **Use command** beside an installed app to fill the field, then select **Save override**.

- **Desktop defaults stay independent.** Changing `$BROWSER` does not overwrite your XDG browser association, and vice versa.
- **Remove Twck override** deletes only that variable from Twck’s file so an earlier setting can take effect again.
- **Mismatch warnings.** Twck warns when a saved command differs from the value inherited in the current session. If the warning remains after signing back in, check your login profile, shell startup files, or compositor settings for another definition. Twck stays desktop-agnostic and does not edit those files.

## Where changes are saved

| Setting | File | When it takes effect |
| --- | --- | --- |
| File types and links | `~/.config/mimeapps.list` (and matching keys in desktop-specific `*-mimeapps.list`) | Immediately (some running apps may need a restart) |
| Terminal emulator | `~/.config/xdg-terminals.list` (or an existing desktop-specific list) | Immediately for `xdg-terminal-exec` |
| `$BROWSER`, `$TERMINAL`, `$EXPLORER`, `$EDITOR`, `$VISUAL` | `~/.config/environment.d/99-twck.conf` | Next sign-in for [systemd user services](https://www.freedesktop.org/software/systemd/man/latest/environment.d.html) |

If `XDG_CONFIG_HOME` is set, it replaces `~/.config` in these paths.

If your systemd user manager stays running between logins (for example, when lingering is enabled), run `systemctl --user daemon-reload` to [reload environment generators](https://www.freedesktop.org/software/systemd/man/latest/systemd.environment-generator.html) before signing out. Sessions started outside systemd may need to import `environment.d` separately.
