# BaconUtil

A client mod for Horizon with Freecam, Auto Clicker, AntiPause, maps, waypoints and a bunch of other stuff

## Install

Drop `baconutil.hmod` into your instance's `horizon-native-mods` folder, run the native build in the launcher and restart the game

Press **Right Shift** to open the menu. Click a module to toggle it or right click for settings

## Build from source

Run this in the repo folder to package the last commit, then install it like usual

```sh
git archive --format=zip --output=baconutil.hmod HEAD Cargo.toml Cargo.lock horizon-mod.toml LICENSE src
```

Licensed under [GPL-3.0-only](LICENSE)
