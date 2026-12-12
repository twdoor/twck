---
title: Theme sync
section: User guide
order: 8
icon: palette
description: Let a theme generator supply Twck’s colors or share settings between configuration files.
---

## Include a palette

By default, Twck looks for an optional `noctalia.toml` beside [config.toml](settings.html#edit-the-configuration). To try your own palette, create a file like `palette.toml` in the same folder and set a color.

```toml
[appearance.colors]
accent_secondary = "#93c5fd"
```

Edit the existing optional include list in `config.toml` to load it.

```toml
[include.optional]
files = ["noctalia.toml", "palette.toml"]
```

Relative paths start from the file that declares them. Twck loads the base values, then the files in `[include]` in order, then `[include.optional]`. Later settings override earlier ones. Missing optional files are skipped.

## Connect Noctalia

From the root of the [Twck repository](https://github.com/twdoor/twck), copy the supplied [template](https://github.com/twdoor/twck/blob/main/config/noctalia.toml.in) into Noctalia’s templates directory.

```sh
config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
install -Dm644 config/noctalia.toml.in "$config_home/noctalia/templates/tw-appmanager.toml"
```

Add this entry to Noctalia’s theme template configuration.

```toml
[theme.templates.user.tw_appmanager]
input_path = "$XDG_CONFIG_HOME/noctalia/templates/tw-appmanager.toml"
output_path = "$XDG_CONFIG_HOME/tw-appmanager/noctalia.toml"
```

Keep `noctalia.toml` in Twck’s optional include list. If you tried the example palette, remove `palette.toml` from the list to let Noctalia set every color.

## Switch between palettes

Choose **Settings → Appearance → Follow theme**. Twck picks up changes to the generated file automatically. To use your own palette again, choose **Local colors** or save a color in the picker. Included settings outside the color palette still apply.
