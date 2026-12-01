# torx-libs

Shared crates for the Torx desktop. The other repos depend on this one
through relative paths, so keep them side by side:

    src/torx-libs/
    src/torx/
    src/torxctl/
    src/screw/
    src/torx-settings/

## Crates

| crate | what it does |
|---|---|
| torx-model | window, mode and workspace types |
| torx-style | CSS subset parser and cascade |
| torx-layout | layout engines (floating is done, tiling and strip are stubs) |
| torx-config | JSONC config, defaults, validation |
| torx-ipc | control protocol between torxctl and the compositor |
| torx-services | desktop entries, icons, clock, battery |
| torx-client | small Wayland client toolkit (window, input, clipboard) used by screw and torx-settings |
| torx-shell | widget tree, flex layout, paint lists, shell widgets |
| torx-lock | placeholder for the session lock client |
| torx-testkit | test fixtures |

## Build

    cargo test

## Credits

The app icons in `crates/torx-shell/assets/icons/app` come from the
Papirus icon theme by the Papirus Development Team (GPL-3.0). See
`crates/torx-shell/assets/icons/app/CREDITS.md`.

Everything else is GPL-3.0 licensed, see LICENSE.
