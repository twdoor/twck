---
title: Settings
section: User guide
order: 8
icon: settings
summary: Set import defaults, choose a browser, and adjust appearance.
description: Open Settings from the sidebar. Choices save immediately, and text fields save after a pause, when you leave the field, or when you press Enter.
---

To manage system-wide default apps, file associations, and session environment variables, see [Default apps](default-apps.html).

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
