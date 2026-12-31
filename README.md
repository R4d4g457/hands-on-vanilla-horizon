# Hands-On Vanilla for Horizon Rust Loader

A port of the [Hands-On Vanilla](https://github.com/Pocky-l/handson-vanilla) mod (by Pocky, MIT License) to the [Horizon Rust Loader](https://github.com/horizon-rust/horizon).

## Features

- **In-world block stations** for vanilla crafting blocks:
  - Crafting Table
  - Furnace / Blast Furnace / Smoker
  - Anvil
  - Grindstone
  - Stonecutter
  - Loom
  - Cartography Table
  - Fletching Table
  - Smithing Table

- **Per-station configuration** - Enable/disable individual stations
- **Master toggle** - Turn the entire mod on/off with F7 key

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

## Current Limitations

This is an early port. The Horizon Rust Loader's API for in-world 3D block stations (similar to Fabric's Diegesis library) is still evolving. Currently:

- The mod intercepts screen opening events for vanilla stations
- Configuration system is fully functional
- Actual 3D in-world station rendering requires additional Horizon API support

## Credits

- **Original mod**: Hands-On Vanilla by [Pocky](https://github.com/Pocky-l/handson-vanilla) (MIT License)
- **Port**: Community port for Horizon Rust Loader
- **Reference**: [Spatial GUI](https://github.com/liqttt/horizon-spatial-gui) for Horizon mod patterns

## License

MIT License - same as the original mod.