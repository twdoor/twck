---
title: Managing apps
section: User guide
order: 4
icon: apps
summary: Add, edit, and launch apps from your library.
description: Choose where your files live, set up launchers, and remove entries when you no longer need them.
---

## Find and edit an entry

Select **All apps** or filter by type in the sidebar. Press <kbd>Ctrl</kbd> + <kbd>F</kbd> to search by name, description, or terminal command. The toolbar switches between list and grid views.

Click an entry to edit it, then choose **Save changes**. Right-click the entry to launch it. A description can span several lines in Twck, but the desktop menu shows it on one line.

## AppImages

Choose **Add app → AppImage** and select the file. Twck can read a name and icon from Type 2 AppImages. You can fill in missing details yourself.

- **Keep in place** leaves the file at its current path. If you move it yourself, edit the entry to point to the new location.
- **Move to AppImages folder** transfers the file into the directory in **Settings → AppImages**. The default is `~/Applications`. To move an AppImage, select the file itself instead of a symbolic link.

Twck makes the file executable when you save it. If the destination already contains a file with the same name, choose a different name or keep the file in place.

## Linux programs

Choose **Add app → Linux program** and select a standalone x86-64 Linux executable. Twck checks the ELF header. If the program came in an archive, extract it first and keep any supporting files beside it.

By default, the program starts in its own directory. Set **Working directory** to an existing folder if the app expects its files somewhere else. This field overrides the [default for executables](settings.html#app-defaults).

## Icons and launch options

- **Icon override** accepts PNG, SVG, JPEG, WebP, or ICO files up to 8 MiB. Choose **Use default icon** in the editor to reset the icon.
- **Terminal command** creates a shortcut in `~/.local/bin`. Start with an ASCII letter or digit and use only letters, digits, dots, underscores, and hyphens. Pick a unique name up to 100 characters long. Arguments passed to the shortcut go to the app.
- **Launch arguments** apply every time a local app starts. Use quotes to keep words together, as in `--profile "Work notes"`.

## Remove an app

Open the entry, select **Remove app**, and review the confirmation. With file deletion unchecked, Twck removes the library entry, generated launchers, and managed icon. Your program stays on disk.

> **Check the displayed path before deleting files.** The file option deletes the AppImage or executable, even if you kept it in place. For eligible Linux programs, the folder option deletes the containing folder and everything in it.
