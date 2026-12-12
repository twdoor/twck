---
title: Import from Gear Lever
section: User guide
order: 6
icon: import
description: Transfer selected AppImage launchers to Twck while keeping their desktop IDs and file locations.
---

## Find the desktop IDs

For the Flatpak version of Gear Lever, list the installed apps in a terminal.

```sh
flatpak run it.mijorus.gearlever --list-installed --json
```

Pick the desktop IDs of the entries you want to transfer. Each must have an existing Gear Lever desktop file in your user applications directory.

## Import the launchers

Replace the example IDs with your own. You can import one or several at a time.

```sh
twck adopt-gear-lever example.desktop another.desktop
```

Twck backs up the original desktop files, replaces the selected launchers, and preserves their desktop IDs, AppImage paths, and supported launch settings. Gear Lever still manages its own library metadata. Keep the original AppImages in place.

## Verify the import

Run `twck list` and launch each entry from your application menu. Use the ID in the first column of `twck list` for future [Twck commands](command-line.html#list-and-launch).

By default the backups are in `~/.local/share/tw-appmanager/gear-lever-launchers/`. Launchers that require a terminal need manual import. If an entry uses a custom wrapper, keep both the wrapper and AppImage at their original paths.
