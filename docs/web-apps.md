---
title: Web apps
section: User guide
order: 5
icon: globe
description: Give a website its own window, menu entry, icon, and optional terminal shortcut.
---

## Choose a browser

Open **Settings → Web apps → Browser executable** and select a browser that supports `--app`, such as Helium or Chromium. Twck starts with `/usr/bin/helium`. This setting applies to every web app in your library.

If Chromium is on your PATH, you can find its executable with this command.

```sh
command -v chromium
```

## Add a website

1. Choose **Add app → Web app** in the graphical interface.
2. Enter an HTTP or HTTPS address, for example `https://calendar.google.com`. Twck assumes HTTPS when you leave out the scheme.
3. Give the app a name such as **Calendar**. Set a terminal command if you want one.
4. Choose an icon or configure favicon lookup, then select **Add app**.

Open the new entry from the application menu. Twck passes the URL to the browser with `--app`. To change the address later, click the entry in Twck and select **Save changes** after editing it.

## Control favicon lookup

When lookup is on and you haven’t supplied an icon, Twck can send the site’s hostname to Google’s favicon service. For a private site, switch to **Favicon lookup off** before adding it. You can use a local file in **Icon override**.
