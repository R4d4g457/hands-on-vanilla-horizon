# Hands-On Vanilla for Horizon Rust Loader

A port of the [Hands-On Vanilla](https://github.com/Pocky-l/handson-vanilla) mod (by Pocky, MIT License) to the [Horizon Rust Loader](https://github.com/horizon-rust/horizon).

## Features

- **Portable stations** while holding a station block item:
  - **Right-click in air** opens that station's menu without placing the block
  - **Sneak + right-click on a block** opens the menu instead of placing
  - **Right-click on a block** (not sneaking) places the block as vanilla
  - Portable menus: Crafting Table, Anvil, Grindstone, Stonecutter, Loom, Cartography
    Table, Smithing Table (via Horizon's `open_station` — the full vanilla workstation menu)
  - Furnace, Blast Furnace, Smoker, Fletching Table have no portable menu API, so they
    always place normally

- **Per-station configuration** — enable/disable individual stations
- **Master toggle** — press F7 in-game to turn the mod on/off

## Building

```bash
# Install cargo-horizon-mod
cargo install --git https://github.com/horizon-rust/horizon cargo-horizon-mod

# Build the mod
cargo horizon-mod build
```

The built `.hmod` file will be at `target/horizon-mod/hands_on_vanilla.hmod`.

## Installation

1. Install [Horizon Launcher](https://playhorizon.dev)
2. Place the `.hmod` file in your Horizon mods folder
3. Enable the mod in the launcher

## Configuration

Press **F7** in-game to toggle the mod on/off. Individual stations can be enabled/disabled in the mod settings menu.

## Differences from the original

The original mod (a Fabric mod using the Diegesis library) replaces the GUI of **placed** station
blocks with in-world 3D interactions. Horizon's mod API has no in-world 3D rendering hooks yet,
so this port instead makes station items **portable workstations**: holding the block item and
right-clicking opens the vanilla station menu directly. Furnaces, smokers, blast furnaces and
fletching tables keep vanilla behavior because Horizon exposes no portable menu for them yet.
Right-clicking a *placed* station block still opens its vanilla screen.

## Credits

- **Original mod**: Hands-On Vanilla by [Pocky](https://github.com/Pocky-l/handson-vanilla) (MIT License)
- **Port**: Community port for Horizon Rust Loader
- **Reference**: [Spatial GUI](https://github.com/liqttt/horizon-spatial-gui) for Horizon mod patterns

## License

MIT License - same as the original mod.