//! Hands-On Vanilla — portable station items for vanilla crafting blocks
//!
//! Horizon Rust port of Hands-On Vanilla (MIT License), originally created by Pocky
//! (https://github.com/Pocky-l/handson-vanilla).
//!
//! Behavior while holding a station block item:
//! - right-click in air: opens that station's vanilla menu (no block placed)
//! - right-click on a block: places the block as vanilla
//! - sneak + right-click on a block: opens the station menu instead of placing
//! Right-clicking a placed station block still opens its vanilla screen.

#![deny(unsafe_code)]

use mod_api::{
    self, ClientHost, Hooks, HostSide, InteractionResult, RegistrationContext,
    Registrar, ScreenClosingEvent, ScreenOpeningEvent, ScreenOpening, SettingChangedEvent,
    SettingSpec, KeyRegistration, KeyConflictContext, UseOnEvent, UseItemEvent,
    ItemPart,
};
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};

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

    /// Returns the MenuKey name for `open_station` (workstations opened without a block).
    /// From Horizon API: crafting, loom, grindstone, cartography_table, stonecutter, smithing, anvil.
    /// Furnace/smoker/blast_furnace are not workstations; they use open_menu instead.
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
            | StationType::FletchingTable => None,
        }
    }

    /// Returns the menu kind for `open_menu` (furnace family opened as chest-like menus).
    pub fn furnace_menu_kind(&self) -> Option<&'static str> {
        match self {
            StationType::Furnace => Some("minecraft:furnace"),
            StationType::BlastFurnace => Some("minecraft:blast_furnace"),
            StationType::Smoker => Some("minecraft:smoker"),
            _ => None,
        }
    }

    pub fn item_id(&self) -> &'static str {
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

/// Part attached to each station block item to open its station menu.
///
/// Right-click in air opens the station; right-click on a block places it as vanilla;
/// sneak + right-click on a block opens the station (the click is aimed at the block,
/// so it must be intercepted before the item's own placement runs).
/// Both sides answer, so the client's placement prediction matches the server.
struct StationItemPart {
    station: StationType,
    item_key: mod_api::ItemKey,
}

// Set when `use_on` saw this click aimed at a block, so the later `use_item`
// (which fires in air AND after a block click passed through) knows not to open.
thread_local! {
    static CLICK_HIT_A_BLOCK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}


#[mod_api::horizon_part]
impl ItemPart for StationItemPart {
    /// Air right-click: open the station. After a block click that nothing consumed,
    /// `use_item` fires too — skip those via the `use_on` flag so blocks still place.
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if CLICK_HIT_A_BLOCK.with(std::cell::Cell::take) {
            return None;
        }
        // Furnace family and fletching table have no portable menu: vanilla use runs.
        if !self.is_enabled() || self.station.station_menu_name().is_none() {
            return None;
        }
        match host {
            HostSide::Server(host) => {
                let host_ref: &dyn mod_api::Host = host;
                let player = event.player_ref(host_ref)?;
                self.open_station_for_player(host, player);
                Some(InteractionResult::SuccessServer)
            }
            // Consume the client prediction so it does not swing or use the item.
            HostSide::Client(_) => Some(InteractionResult::Consume),
        }
    }

    /// Right-click aimed at a block: place normally unless sneaking, which opens the station.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        CLICK_HIT_A_BLOCK.with(|f| f.set(true));
        if !self.is_enabled() || self.station.station_menu_name().is_none() {
            return None;
        }

        let sneaking = match &host {
            HostSide::Server(server) => {
                let host_ref: &dyn mod_api::Host = *server;
                let Some(player) = event.player_ref(host_ref) else { return None };
                player.is_secondary_use_active(host_ref) == Some(true)
            }
            // The client's own read of the shift key, so its prediction matches.
            HostSide::Client(client) => client.modifiers().shift(),
        };
        if !sneaking {
            return None; // vanilla placement runs
        }
        match host {
            HostSide::Server(host) => {
                let host_ref: &dyn mod_api::Host = host;
                let player = event.player_ref(host_ref)?;
                self.open_station_for_player(host, player);
                Some(InteractionResult::SuccessServer)
            }
            HostSide::Client(_) => Some(InteractionResult::Consume),
        }
    }
}

impl StationItemPart {
    fn is_enabled(&self) -> bool {
        if let Ok(rt) = runtime().lock() {
            rt.is_station_enabled(self.station)
        } else {
            false
        }
    }

    /// Opens the station menu for `player` on the server. Station types without a
    /// portable menu API (furnace family, fletching table) do nothing here, so their
    /// items place as vanilla.
    fn open_station_for_player(&self, host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef) {
        let Some(name) = self.station.station_menu_name() else { return };
        let Some(menu_key) = self.resolve_menu_key(host, name) else {
            log::warn!("Hands-On Vanilla: menu key {name} not found");
            return;
        };
        // The menu stays valid while the player holds the station item (`keep`),
        // so closing it by dropping the item works like walking away from a block.
        if let Err(err) = player.open_station(host, menu_key, vec![], vec![self.item_key]) {
            log::warn!("Hands-On Vanilla: open_station failed: {err:?}");
        }
    }

    fn resolve_menu_key(&self, host: &dyn mod_api::Host, name: &str) -> Option<mod_api::MenuKey> {
        host.menu_keys().into_iter().find(|key| key.id(host) == name)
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

        // Attach ItemPart to each station block item
        for station in StationType::all() {
            let item_key = registrar.item_key(station.item_id());
            let part = Arc::new(StationItemPart { station: *station, item_key });
            registrar.attach_item_part(item_key, MOD_ID, part);
        }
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

    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        let screen_id = event.new.id;

        // Allow vanilla screen to open for placed stations (config is informational only)
        for station in StationType::all() {
            if screen_id == station.screen_id() {
                if let Ok(rt) = runtime().lock()
                    && rt.is_station_enabled(*station)
                {
                    log::info!("Hands-On Vanilla: Station screen opened: {}", screen_id);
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