---
title: Quick start
section: Getting started
order: 3
icon: rocket
description: Turn a downloaded AppImage into an entry you can open from your application menu or terminal.
---

## Add your first app

1. [Install Twck](installation.html) and open **Twck** from your application menu.
2. Select **Add app** or press <kbd>Ctrl</kbd> + <kbd>N</kbd>. Choose **AppImage** and browse to the file.
3. Choose **Keep in place** if the file is already in its permanent location. If it’s in Downloads, choose **Move to AppImages folder** to put it in `~/Applications` by default.
4. Check the name and icon. For this example, enter `Notes` for **Name** and `my-notes` for **Terminal command**.
5. Select **Add app** to save. Twck creates the menu entry and the optional terminal shortcut.

If you have a standalone executable, choose [Linux program](managing-apps.html#linux-programs) instead. You can also [turn a website into an app](web-apps.html).

## Launch it

Find **Notes** in your desktop’s application menu. Inside Twck, **right-click** the entry to launch it. A regular click opens the editor.

If you set the terminal command above, you can now run it from any directory with `~/.local/bin` on your [PATH](troubleshooting.html#command-not-found).

```sh
my-notes
```

## Import from your file manager

For the next app, right-click an AppImage or a file ending in `.x86_64` and choose **Open With → Twck**. A smaller window called **Little Twck** opens.

Choose **Save** to register the app or **Save and Open** to launch it too. With several files selected, Twck shows them one at a time and closes after the last file. You can start the same review [from the terminal](command-line.html#review-files).
