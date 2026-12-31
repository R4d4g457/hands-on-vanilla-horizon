# Hands-On Vanilla Horizon Port - Handover to Claude Code

## Project Overview
This is an attempt to port the **Hands-On Vanilla** Minecraft mod (by Pocky, MIT Licensed) to the Horizon Rust Loader.

Repository: https://github.com/R4d4g457/hands-on-vanilla-horizon

## Current State

### Files Created
- `Cargo.toml` - Rust package configuration
- `horizon-mod.toml` - Mod manifest for Horizon
- `src/lib.rs` - Main mod implementation
- `assets/hands-on-vanilla/lang/en_us.json` - English translations
- `README.md` - Project documentation (needs update)

### Key Challenge
The original Hands-On Vanilla uses **Diegesis**, a Fabric/Java library for in-world block interfaces. The Horizon Rust Loader's current API is primarily designed for HUD/inventory screen modifications (like Spatial GUI).

## What the Mod Currently Does
- Registers block stations for crafting tables, furnaces, anvils, etc.
- Provides configuration settings to toggle each station type
- Handles screen opening events for vanilla menus
- Has limited 3D interaction capabilities

## Limitations
1. **No native station API** - Horizon's content mod API doesn't yet have direct equivalents to Diegesis's `Diegesis.station()`
2. **Missing features** - Full in-world 3D stations with hand interactions require more advanced game engine features
3. **API is evolving** - The Rust API may change as Horizon develops

## Next Steps Needed

### 1. Build the Mod
\`\`\`bash
cargo horizon-mod build
\`\`\`

### 2. Test the Output
Check `target/horizon-mod/hands-on-vanilla.hmod`

### 3. Fix API Issues
The current `src/lib.rs` uses APIs that may not exist. You'll likely need to:
- Check actual Horizon API available
- Update station registration code
- Potentially use different hooks

### 4. Create Icon
Add `icon.png` (128x128 PNG) to the repo root

### 5. Submit to Registry
PR to https://github.com/horizon-rust/horizon-mods

## Original Mod Credit
- Hands-On Vanilla by Pocky
- MIT License
- https://github.com/Pocky-l/handson-vanilla

## Port Credit  
- Ported for Horizon Rust Loader
- https://github.com/R4d4g457/hands-on-vanilla-horizon

## Key Resources
- Horizon Modding Docs: https://github.com/horizon-rust/horizon/tree/main/docs/modding
- Spatial GUI Port (reference): https://github.com/liqttt/horizon-spatial-gui
- Horizon Mods Registry: https://github.com/horizon-rust/horizon-mods
- Horizon Launcher: https://playhorizon.dev

## Contact
User: saxonmeers
Goal: Complete the Hands-On Vanilla → Horizon Rust Loader port

---

## For Claude Code: Where You Need to Look

1. **Check `src/lib.rs`** - May have API issues, use Spatial GUI as reference for correct hooks
2. **Verify `horizon-mod.toml`** - May need to update native.mixin configurations
3. **Check Horizon SDK** - Use `cargo horizon-mod build` output to understand available APIs
4. **Look at Spatial GUI** for working native mod patterns

Start by trying to build and report what APIs are missing!
