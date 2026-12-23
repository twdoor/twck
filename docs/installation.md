---
title: Installation
section: Getting started
order: 2
icon: download
description: Install Twck for your Linux account, run the portable AppImage, or build it from source.
---

## Install for your account

On **x86-64 Linux**, run the installer as your regular user. It needs `curl`, `flock`, `desktop-file-utils`, and `shared-mime-info`. The AppImage uses your system’s FUSE support, graphics drivers, and desktop portal.

{% include install.html %}

The installer checks the AppImage against the release checksum, installs it at `~/.local/bin/twck`, and registers **Twck** in the application menu and **Open With** list. You can [read the installer](https://github.com/twdoor/twck/blob/main/install.sh) before running it.

Open Twck from the menu or check the installed version in a terminal.

```sh
twck --version
```

If your shell can’t find `twck`, [add the install directory to your PATH](troubleshooting.html#command-not-found). Then [add your first app](quick-start.html).

## Run the portable AppImage

Download [Twck-x86_64.AppImage](https://github.com/twdoor/twck/releases/latest/download/Twck-x86_64.AppImage) and put it somewhere you plan to keep it. From that directory, make the file executable and open it.

```sh
chmod +x Twck-x86_64.AppImage
./Twck-x86_64.AppImage
```

The same file accepts [command-line options](command-line.html), such as `./Twck-x86_64.AppImage list`. If you move it later, run `./Twck-x86_64.AppImage install-desktop` from its new directory to reconnect the launchers. Portable runs use the same [library and settings](files.html) as an installed copy.

## Update Twck

The app checks GitHub Releases when it opens. To check manually, go to **Settings → Updates → Check for updates**. Enable **Include prereleases** if you want to try test versions.

When an update is available, choose **Update**, then **Restart Twck**. Twck verifies the download and replaces the running AppImage. You need write access to its directory.

You can also rerun the installer for the latest stable version. To select a specific [release](https://github.com/twdoor/twck/releases), pass its tag to the downloaded script, for example `sh install.sh v0.2.2`.

## Build from source

Use Rust 1.95 or later, a C compiler, and the GPUI development libraries. On Fedora these include `glib2-devel`, `libxkbcommon-devel`, `libxkbcommon-x11-devel`, `libxcb-devel`, `fontconfig-devel`, `freetype-devel`, and `wayland-devel`. The graphical app needs Vulkan and a desktop portal with a file chooser.

```sh
git clone https://github.com/twdoor/twck.git
cd twck
cargo build --locked
install -Dm755 target/debug/twck "$HOME/.local/bin/twck"
"$HOME/.local/bin/twck" install-desktop
```

This installs the debug build at the same path as the installer. To update a source build, rebuild and reinstall it. If you used TW App Manager, the registration step reconnects your existing entries to Twck.
