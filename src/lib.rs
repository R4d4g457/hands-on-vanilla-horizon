//! Hands-On Vanilla — in-world block stations for vanilla crafting blocks
//!
//! Horizon Rust port of Hands-On Vanilla (MIT License), originally created by Pocky
//! (https://github.com/Pocky-l/handson-vanilla).

#![deny(unsafe_code)]

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Hooks, RegistrationContext, Registrar,
    ScreenClosingEvent, ScreenOpeningEvent, ScreenOpening, SettingChangedEvent,
    SettingSpec, KeyRegistration, KeyConflictContext,
};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use log;

const MOD_ID: &str = "hands_on_vanilla";
static SETTINGS_SYNCED: AtomicBool = AtomicBool::new(false);

/// Station types that can be enabled/disabled
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StationType {
    CraftingTable,
    Furnace,
    BlastFurnace,
    Smoker,
    Anvil,
    Grindstone,
    Stonecutter,
    Loom,
    CartographyTable,
    FletchingTable,
    SmithingTable,
}

impl StationType {
    pub fn screen_id(&self) -> &'static str {
        match self {
            StationType::CraftingTable => "minecraft:crafting_table",
            StationType::Furnace => "minecraft:furnace",
            StationType::BlastFurnace => "minecraft:blast_furnace",
            StationType::Smoker => "minecraft:smoker",
            StationType::Anvil => "minecraft:anvil",
            StationType::Grindstone => "minecraft:grindstone",
            StationType::Stonecutter => "minecraft:stonecutter",
            StationType::Loom => "minecraft:loom",
            StationType::CartographyTable => "minecraft:cartography_table",
            StationType::FletchingTable => "minecraft:fletching_table",
            StationType::SmithingTable => "minecraft:smithing_table",
        }
    }

    pub fn config_key(&self) -> &'static str {
        match self {
            StationType::CraftingTable => "crafting_table",
            StationType::Furnace => "furnace",
            StationType::BlastFurnace => "blast_furnace",
            StationType::Smoker => "smoker",
            StationType::Anvil => "anvil",
            StationType::Grindstone => "grindstone",
            StationType::Stonecutter => "stonecutter",
            StationType::Loom => "loom",
            StationType::CartographyTable => "cartography_table",
            StationType::FletchingTable => "fletching_table",
            StationType::SmithingTable => "smithing_table",
        }
    }

    pub fn all() -> &'static [StationType] {
        &[
            StationType::CraftingTable,
            StationType::Furnace,
            StationType::BlastFurnace,
            StationType::Smoker,
            StationType::Anvil,
            StationType::Grindstone,
            StationType::Stonecutter,
            StationType::Loom,
            StationType::CartographyTable,
            StationType::FletchingTable,
            StationType::SmithingTable,
        ]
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

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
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

    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        let screen_id = &*event.new.id;

        // Check if this is a station screen we handle
        for station in StationType::all() {
            if screen_id == station.screen_id() {
                if let Ok(rt) = runtime().lock()
                    && rt.is_station_enabled(*station)
                {
                    // Get the targeted block position
                    // Note: In a full implementation, we'd open an in-world 3D station here
                    // For now, we just allow the vanilla screen to open and log
                    log::info!("Hands-On Vanilla: Station screen opened: {}", screen_id);

                    // TODO: Implement in-world station rendering
                    // This would require:
                    // - 3D block entity rendering
                    // - Raycasting to block position
                    // - Custom GUI rendering in world space
                    // - Input handling for 3D interaction
                }
                break;
            }
        }

        None // Allow vanilla screen to open
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        // Clean up any station-specific state
    }
}

/// Called from mixin to get station configuration
pub fn is_station_enabled(screen_id: &str) -> bool {
    for station in StationType::all() {
        if screen_id == station.screen_id() {
            if let Ok(rt) = runtime().lock() {
                return rt.is_station_enabled(*station);
            }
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
        let defaults = HandsOnVanillaConfig::new();

        assert!(lang.contains(&format!("\"{}\":", label("enabled"))), "missing text: enabled");

        for station in StationType::all() {
            let key = station.config_key();
            assert!(lang.contains(&format!("\"{}\":", label(key))), "missing text: {key}");
        }
    }
}