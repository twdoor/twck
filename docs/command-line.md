---
title: Command line
section: Reference
order: 10
icon: terminal
summary: Import, list, and launch apps from the terminal.
description: Use the twck command to manage local apps and launch any entry in your library.
---

Run `twck` without arguments to open the graphical app. Use `twck --help` for the command list or `twck add --help` to see all import options. When running the portable version, substitute `./Twck-x86_64.AppImage` for `twck`.

## Review files

Open one or more files in [Little Twck](quick-start.html#import-from-your-file-manager). The window lets you review each entry before saving.

```sh
twck --open ./Example.AppImage ./tool.x86_64
```

## Add a local app

Supply the file type and path. Change the example filenames to match your files. Create [web apps](web-apps.html) in the graphical interface.

```sh
twck add appimage ./Example.AppImage --name Example --keep-in-place --terminal-command example
```

```sh
twck add native ./tool.x86_64 --name "Example Tool" --icon ./tool.svg -- --profile work
```

| Option | Effect |
| --- | --- |
| `--name`, `--description` | Set the display name and menu comment. |
| `--icon` | Supply an icon file. |
| `--terminal-command` | Create a short command in `~/.local/bin`. |
| `--move` | Move an AppImage into your configured directory. |
| `--keep-in-place` | Keep the AppImage at its current path. Without either flag, Twck uses your import default. |
| `--working-directory` | Start the app in an existing folder. |
| `--` | Save all following arguments for every launch when used with `add`. |

## List and launch

```sh
twck list
```

Each row shows the **ID**, type, name, and target path or URL. Use the first column with `launch` and `remove`. The ID can differ from the display name and terminal command.

```sh
twck launch example
twck launch example -- --help
```

Extra arguments after `--` with `launch` apply only to that invocation. Twck appends them after any saved launch arguments.

## Remove an entry

Replace `example` with the ID you checked in `twck list`. This removes the entry and its launchers and keeps the original program file.

```sh
twck remove example
```

Use `--delete-appimage` only if you also want to delete an AppImage that Twck previously moved. For other file deletion options, [review the paths in the editor](managing-apps.html#remove-an-app).

## Register desktop launchers

```sh
twck install-desktop
```

Register Twck and its **Open With** file types for your account. This also reconnects existing desktop and terminal launchers to the current Twck executable.

To transfer existing AppImage launchers, see [Import from Gear Lever](gear-lever.html) for the `adopt-gear-lever` command.
