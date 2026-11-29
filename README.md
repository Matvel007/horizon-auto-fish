# Auto-Fish for Horizon

[![English](https://img.shields.io/badge/lang-English-2f81f7)](README.md)
[![Русский](https://img.shields.io/badge/lang-Русский-d73a49)](README.ru.md)

<img src="docs/icon.png" alt="Auto-Fish" width="96" align="right">

Auto-fishing for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3, rewritten in Rust).

Sneak with a fishing rod in hand to turn the mode on, sneak again to turn it off. While the mode is
on, the mod casts the rod, waits for a bite and reels in, then casts again — by itself.

![Auto-Fish turned on: the ON notice above the crosshair while the bobber sits in the water](docs/on.jpg)

## Install

The mod is built to WebAssembly: **nothing to compile**, the game loads it in its own sandbox with
time and memory limits.

1. Download `auto_fish.hmod` from the [latest release](https://github.com/Matvel007/horizon-auto-fish/releases/latest).
2. Put the file into the `horizon-mods/` folder next to `options.txt` (the Horizon game folder;
   create it if it is missing).
3. Add this line to `horizon-mods.txt` in the same folder:

   ```text
   mod.auto_fish:true
   ```

4. Restart the game. The log shows `wasm mods loaded (1)`.

To turn it off, set `false` on that line. To remove it, delete the file and the line.

That is the whole install. The launcher's **Mods → Add from GitHub** takes native mods only, so for
a WebAssembly package it answers `not a native package` — ignore that field.

## Usage

1. Hold a fishing rod in your main hand.
2. Sneak — an `Auto-Fish: ON` notice appears on screen (green stripe) and a short sound plays.
   Sneak again with the rod — `Auto-Fish: OFF` (red stripe) and a lower sound.
3. Look at the water: the mod casts, waits for a bite and reels in.
4. Sneak with the rod once more to turn it off.

![Auto-Fish turned off: the OFF notice with its red stripe](docs/off.jpg)

The notice stays for 2.5 seconds and fades out on its own; it does not cover the hotbar and does not
get in the way. Put the rod away and the mod goes quiet until you take it back — the mode itself is
not reset.

## How it works

Everything happens on the client, so the server sees an ordinary player:

- a bite is detected from the `minecraft:entity.fishing_bobber.splash` sound, which the vanilla
  bobber plays exactly when it bites;
- casting and reeling go through the ordinary `key.use` mapping, so they travel as the same packets
  a hand sends;
- other players' bites are filtered out by distance: your own bobber is always close to you;
- the notice is drawn by the mod's own HUD layer (`register_gui_layers` → `AboveAll`), with no
  mixins and no changes to vanilla elements.

The mod does not touch game files, does not patch its code and sends nothing over the network.

## Build from source

You need Rust 1.99.1 (the one the launcher pins) and `cargo horizon-mod`:

```sh
rustup toolchain install 1.99.1 --component rust-src --target wasm32-unknown-unknown
cargo install --locked --git https://github.com/rdbtCVS/horizon --rev f1bb66f353cf67f2aa4665293fc75c8d91186fc7 cargo-horizon-mod
cargo horizon-mod update        # fetch the SDK into .horizon/sdk/
cargo horizon-mod build --wasm  # produce target/horizon-mod/auto_fish.hmod
```

Check the package without running its code:

```sh
cargo horizon-mod check target/horizon-mod/auto_fish.hmod
```

`cargo horizon-mod update` takes the SDK from Horizon's signed releases. If no SDK is published for
your build yet, build one from the game sources (`tools/prebuilt_game.py build`) — or build the mod
right inside a game checkout, then the tool uses that tree.

## Compatibility

| | |
| --- | --- |
| Minecraft | 26.3 |
| Horizon | Nightly 2026-11-22 (`f1bb66f`); built against its API 0.2 |
| Side | client |
| Capabilities | `registries` (declared by the manifest; the mod registers no content) |
| Sandbox | yes, WebAssembly |

## Licence

MIT, see [LICENSE](LICENSE).
