//! Hands-On Vanilla — in-world station interactions for vanilla blocks
//!
//! Horizon Rust port of Hands-On Vanilla (MIT License), originally created by Pocky
//! (https://github.com/Pocky-l/handson-vanilla).
//!
//! Original behavior (client-side only, works on any server):
//! - Right-click a PLACED station block → opens in-world 3D interaction (no menu screen)
//! - Camera glides to block top, items placed physically on block
//! - Supported: crafting table, furnaces, stonecutter, smithing table, grindstone,
//!   brewing stand, anvil, enchanting table, lectern, loom, cartography table
//!
//! This port (Horizon limitations):
//! - Intercepts right-click on placed station blocks
//! - Cancels vanilla GUI, opens custom mod screen instead
//! - Note: Full 3D in-world rendering (Diegesis) not available in Horizon API

#![deny(unsafe_code)]

use mod_api::{
    self, ClientHost, DrawContext, Flow, Hooks, HostSide, InteractionResult, RegistrationContext,
    Registrar, RightClickBlockEvent, ScreenClosingEvent, ScreenOpeningEvent, ScreenOpening,
    ScreenRenderPostEvent, ScreenView, SettingChangedEvent, SettingSpec, KeyRegistration,
    KeyConflictContext, TriState, BlockKey, ItemKey, LevelRef, text::Text,
};
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};

const MOD_ID: &str = "hands_on_vanilla";
static SETTINGS_SYNCED: AtomicBool = AtomicBool::new(false);

/// Station block types (matching original mod)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StationType {
    CraftingTable,
    Furnace,
    BlastFurnace,
    Smoker,
    Stonecutter,
    SmithingTable,
    Grindstone,
    BrewingStand,
    Anvil,
    EnchantingTable,
    Lectern,
    Loom,
    CartographyTable,
}

impl StationType {
    /// Vanilla block ID
    pub fn block_id(&self) -> &'static str {
        match self {
            StationType::CraftingTable => "minecraft:crafting_table",
            StationType::Furnace => "minecraft:furnace",
            StationType::BlastFurnace => "minecraft:blast_furnace",
            StationType::Smoker => "minecraft:smoker",
            StationType::Stonecutter => "minecraft:stonecutter",
            StationType::SmithingTable => "minecraft:smithing_table",
            StationType::Grindstone => "minecraft:grindstone",
            StationType::BrewingStand => "minecraft:brewing_stand",
            StationType::Anvil => "minecraft:anvil",
            StationType::EnchantingTable => "minecraft:enchanting_table",
            StationType::Lectern => "minecraft:lectern",
            StationType::Loom => "minecraft:loom",
            StationType::CartographyTable => "minecraft:cartography_table",
        }
    }

    /// Screen ID that vanilla opens for this block
    pub fn screen_id(&self) -> &'static str {
        match self {
            StationType::CraftingTable => "minecraft:crafting_table",
            StationType::Furnace => "minecraft:furnace",
            StationType::BlastFurnace => "minecraft:blast_furnace",
            StationType::Smoker => "minecraft:smoker",
            StationType::Stonecutter => "minecraft:stonecutter",
            StationType::SmithingTable => "minecraft:smithing_table",
            StationType::Grindstone => "minecraft:grindstone",
            StationType::BrewingStand => "minecraft:brewing_stand",
            StationType::Anvil => "minecraft:anvil",
            StationType::EnchantingTable => "minecraft:enchanting_table",
            StationType::Lectern => "minecraft:lectern",
            StationType::Loom => "minecraft:loom",
            StationType::CartographyTable => "minecraft:cartography_table",
        }
    }

    /// Config key
    pub fn config_key(&self) -> &'static str {
        match self {
            StationType::CraftingTable => "crafting_table",
            StationType::Furnace => "furnace",
            StationType::BlastFurnace => "blast_furnace",
            StationType::Smoker => "smoker",
            StationType::Stonecutter => "stonecutter",
            StationType::SmithingTable => "smithing_table",
            StationType::Grindstone => "grindstone",
            StationType::BrewingStand => "brewing_stand",
            StationType::Anvil => "anvil",
            StationType::EnchantingTable => "enchanting_table",
            StationType::Lectern => "lectern",
            StationType::Loom => "loom",
            StationType::CartographyTable => "cartography_table",
        }
    }

    /// Menu type for portable station (open_station) - None for furnace family
    pub fn station_menu_name(&self) -> Option<&'static str> {
        match self {
            StationType::CraftingTable => Some("minecraft:crafting"),
            StationType::Loom => Some("minecraft:loom"),
            StationType::Grindstone => Some("minecraft:grindstone"),
            StationType::CartographyTable => Some("minecraft:cartography_table"),
            StationType::Stonecutter => Some("minecraft:stonecutter"),
            StationType::SmithingTable => Some("minecraft:smithing"),
            StationType::Anvil => Some("minecraft:anvil"),
            StationType::Furnace
            | StationType::BlastFurnace
            | StationType::Smoker
            | StationType::BrewingStand
            | StationType::EnchantingTable
            | StationType::Lectern => None,
        }
    }

    /// Menu kind for block entity menu (open_menu) - furnace family, etc.
    pub fn block_menu_kind(&self) -> Option<&'static str> {
        match self {
            StationType::Furnace => Some("minecraft:furnace"),
            StationType::BlastFurnace => Some("minecraft:blast_furnace"),
            StationType::Smoker => Some("minecraft:smoker"),
            StationType::BrewingStand => Some("minecraft:brewing_stand"),
            StationType::EnchantingTable => Some("minecraft:enchantment"),
            _ => None,
        }
    }

    pub fn all() -> &'static [StationType] {
        &[
            StationType::CraftingTable,
            StationType::Furnace,
            StationType::BlastFurnace,
            StationType::Smoker,
            StationType::Stonecutter,
            StationType::SmithingTable,
            StationType::Grindstone,
            StationType::BrewingStand,
            StationType::Anvil,
            StationType::EnchantingTable,
            StationType::Lectern,
            StationType::Loom,
            StationType::CartographyTable,
        ]
    }

    /// Check if a block key matches this station type
    pub fn matches_block(&self, block_key: BlockKey, host: &dyn mod_api::Host) -> bool {
        let state_block_id = block_key.id(host);
        self.block_id() == state_block_id
    }
}

/// Configuration for each station
#[derive(Default)]
struct HandsOnVanillaConfig {
    enabled: bool,
    stations: std::collections::HashMap<StationType, bool>,
}

impl HandsOnVanillaConfig {
    fn new() -> Self {
        let mut stations = std::collections::HashMap::new();
        for station in StationType::all() {
            stations.insert(*station, true);
        }
        Self {
            enabled: true,
            stations,
        }
    }

    fn is_station_enabled(&self, station: StationType) -> bool {
        self.enabled && self.stations.get(&station).copied().unwrap_or(false)
    }
}

static RUNTIME: OnceLock<Mutex<HandsOnVanillaConfig>> = OnceLock::new();

fn runtime() -> &'static Mutex<HandsOnVanillaConfig> {
    RUNTIME.get_or_init(|| Mutex::new(HandsOnVanillaConfig::new()))
}

fn label(key: &str) -> String {
    format!("{MOD_ID}.setting.{key}")
}

fn register_setting(registrar: &mut dyn Registrar, category: &str, spec: SettingSpec) {
    let key = spec.key.clone();
    let tooltip = format!("{}.tooltip", label(&key));
    let _ = registrar.register_setting(spec.tooltip(&tooltip));
    let _ = registrar.categorize_setting(&key, &format!("{MOD_ID}.category.{category}"));
}

fn sync_all_settings(host: &dyn ClientHost, cfg: &mut HandsOnVanillaConfig) {
    if let Some(v) = host.setting_bool("enabled") {
        cfg.enabled = v;
    }
    for station in StationType::all() {
        if let Some(v) = host.setting_bool(station.config_key()) {
            cfg.stations.insert(*station, v);
        }
    }
}

/// Client-side state for the currently open station
struct StationState {
    station: StationType,
    block_pos: [i32; 3],
}

static CURRENT_STATION: OnceLock<Mutex<Option<StationState>>> = OnceLock::new();

fn current_station() -> &'static Mutex<Option<StationState>> {
    CURRENT_STATION.get_or_init(|| Mutex::new(None))
}

#[derive(Default)]
struct HandsOnVanillaMod;

#[mod_api::horizon_mod]
impl Hooks for HandsOnVanillaMod {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        let defaults = HandsOnVanillaConfig::new();

        // Master enable toggle
        register_setting(
            registrar,
            "general",
            SettingSpec::toggle("enabled", label("enabled"), defaults.enabled),
        );

        // Per-station toggles
        for station in StationType::all() {
            let key = station.config_key();
            register_setting(
                registrar,
                "stations",
                SettingSpec::toggle(key, label(key), *defaults.stations.get(station).unwrap()),
            );
        }

        // Key binding to toggle mod
        registrar.register_key_mapping(
            KeyRegistration::new("toggle", "key.keyboard.f7")
                .label("key.hands_on_vanilla.toggle")
                .category("key.categories.hands_on_vanilla")
                .context(KeyConflictContext::Universal),
        );
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _event: &mut SettingChangedEvent<'_>) {
        if let Ok(mut rt) = runtime().lock() {
            sync_all_settings(host, &mut rt);
            SETTINGS_SYNCED.store(true, Ordering::Relaxed);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ClientTickPostEvent) {
        if !SETTINGS_SYNCED.swap(true, Ordering::Relaxed)
            && let Ok(mut rt) = runtime().lock()
        {
            sync_all_settings(host, &mut rt);
        }

        // Toggle mod with key
        if host.consume_click(MOD_ID, "toggle")
            && let Ok(mut rt) = runtime().lock()
        {
            rt.enabled = !rt.enabled;
            let val = if rt.enabled { "true" } else { "false" };
            host.set_setting(MOD_ID, "enabled", val);
        }
    }

    /// Intercept right-click on blocks (both sides)
    /// If it's a station block we handle, cancel vanilla block use and open our UI
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        // Check if mod is enabled
        let Ok(rt) = runtime().lock() else {
            return Flow::Continue;
        };
        if !rt.enabled {
            return Flow::Continue;
        }

        let click = event.click;
        let pos = click.pos;

        // Cancel vanilla block use on BOTH sides (prevents GUI opening)
        *event.use_block = TriState::False;

        match host {
            HostSide::Client(client) => {
                // Get the client level to read the block at the clicked position
                let session = client.client_session();
                let Some(level) = session.client_level() else {
                    return Flow::Continue;
                };

                let host_ref: &dyn mod_api::Host = client;
                let Some(block_state) = level.block_state(host_ref, pos) else {
                    return Flow::Continue;
                };

                // Get the block key from the state (no host needed)
                let block_key = block_state.block();

                // Check if this is a station block we handle
                let mut matched_station = None;
                for station in StationType::all() {
                    if rt.is_station_enabled(*station) {
                        // Check if block matches by comparing block IDs
                        let block_id = station.block_id();
                        let state_block_id = block_key.id(host_ref);
                        if state_block_id == block_id {
                            matched_station = Some(*station);
                            break;
                        }
                    }
                }

                let Some(station) = matched_station else {
                    return Flow::Continue;
                };

                log::info!("Hands-On Vanilla (client): Intercepted right-click on {} at {:?}", station.block_id(), pos);

                // Store current station state
                if let Ok(mut state) = current_station().lock() {
                    *state = Some(StationState {
                        station,
                        block_pos: pos,
                    });
                }

                // Open our custom mod screen
                let _ = client.mod_screen_open(MOD_ID);
            }
            HostSide::Server(server) => {
                // On server: get the acting player's level
                let Some(player) = server.players().acting_player() else {
                    return Flow::Continue;
                };
                let host_ref: &dyn mod_api::Host = server;
                let Some(level) = player.level(host_ref) else {
                    return Flow::Continue;
                };

                let Some(block_state) = level.block_state(host_ref, pos) else {
                    return Flow::Continue;
                };

                // Get the block key from the state (no host needed)
                let block_key = block_state.block();

                // Check if this is a station block we handle
                let mut matched_station = None;
                for station in StationType::all() {
                    if rt.is_station_enabled(*station) {
                        // Check if block matches by comparing block IDs
                        let block_id = station.block_id();
                        let state_block_id = block_key.id(host_ref);
                        if state_block_id == block_id {
                            matched_station = Some(*station);
                            break;
                        }
                    }
                }

                let Some(station) = matched_station else {
                    return Flow::Continue;
                };

                log::info!("Hands-On Vanilla (server): Intercepted right-click on {} at {:?}", station.block_id(), pos);
            }
        }

        Flow::Continue
    }

    /// Cancel vanilla station screens, we handle rendering in our mod screen
    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        let screen_id = event.new.id;

        // Check if this is a station screen we want to replace
        let Ok(rt) = runtime().lock() else {
            return None;
        };

        for station in StationType::all() {
            if screen_id == station.screen_id() && rt.is_station_enabled(*station) {
                log::info!("Hands-On Vanilla: Canceling vanilla screen {}", screen_id);
                return Some(ScreenOpening::Cancel);
            }
        }

        None
    }

    /// Render our custom station UI in the mod screen
    fn screen_render_post(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenRenderPostEvent<'_>,
    ) {
        // Only render if our mod screen is open
        if event.screen.id != "mod" {
            return;
        }

        let Ok(state_guard) = current_station().lock() else {
            return;
        };
        let Some(station_state) = state_guard.as_ref() else {
            return;
        };

        let station = station_state.station;

        // Draw the station UI using DrawContext
        draw_station_ui(event.draw, station);
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        // Clear station state when our screen closes
        if let Ok(mut state) = current_station().lock() {
            *state = None;
        }
    }
}

/// Draw a simplified 2D station UI overlay
/// In the original mod, this would be 3D in-world rendering via Diegesis
fn draw_station_ui(draw: &mut dyn DrawContext, station: StationType) {
    // Get screen dimensions
    let [width, height] = draw.size();

    // Draw a semi-transparent background panel
    let panel_w = 300.0;
    let panel_h = 200.0;
    let x = (width - panel_w) / 2.0;
    let y = (height - panel_h) / 2.0;

    // Background
    draw.fill([x, y, panel_w, panel_h], 0x80_000000);

    // Title
    let title = match station {
        StationType::CraftingTable => "Crafting Table",
        StationType::Furnace => "Furnace",
        StationType::BlastFurnace => "Blast Furnace",
        StationType::Smoker => "Smoker",
        StationType::Stonecutter => "Stonecutter",
        StationType::SmithingTable => "Smithing Table",
        StationType::Grindstone => "Grindstone",
        StationType::BrewingStand => "Brewing Stand",
        StationType::Anvil => "Anvil",
        StationType::EnchantingTable => "Enchanting Table",
        StationType::Lectern => "Lectern",
        StationType::Loom => "Loom",
        StationType::CartographyTable => "Cartography Table",
    };

    draw.text(title, [x + 10.0, y + 10.0], 0xFFFFFFFF, true);

    // Station-specific UI placeholder
    let desc = match station {
        StationType::CraftingTable => "3x3 Crafting Grid (2D fallback)",
        StationType::Furnace | StationType::BlastFurnace | StationType::Smoker => "Fuel / Input / Output slots",
        StationType::Stonecutter => "Stonecutting recipes",
        StationType::SmithingTable => "Netherite upgrade / Armor trim",
        StationType::Grindstone => "Repair / Disenchant",
        StationType::BrewingStand => "Brewing slots",
        StationType::Anvil => "Repair / Rename / Combine",
        StationType::EnchantingTable => "Enchantment slots",
        StationType::Lectern => "Book display",
        StationType::Loom => "Banner patterns",
        StationType::CartographyTable => "Map cloning / extending",
    };
    draw.text(desc, [x + 10.0, y + 40.0], 0xFFCCCCCC, false);

    // Hint
    draw.text("Press Escape to close", [x + 10.0, y + panel_h - 30.0], 0xFF888888, false);
}

/// Whether the station whose screen id is `screen_id` is enabled in the runtime config.
pub fn is_station_enabled(screen_id: &str) -> bool {
    for station in StationType::all() {
        if screen_id == station.screen_id()
            && let Ok(rt) = runtime().lock()
        {
            return rt.is_station_enabled(*station);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_has_text_and_default() {
        let lang = include_str!("../assets/hands_on_vanilla/lang/en_us.json");
        let _defaults = HandsOnVanillaConfig::new();

        assert!(lang.contains(&format!("\"{}\":", label("enabled"))), "missing text: enabled");

        for station in StationType::all() {
            let key = station.config_key();
            assert!(lang.contains(&format!("\"{}\":", label(key))), "missing text: {key}");
        }
    }
}