// Mixin helper for checking if a station is enabled
// Called from horizon_client::game::native_hooks::use_item_on_block::Game::native_use_item_on_block (HEAD mixin)

fn station_check(
    game: &mut Game<'_>,
    click: &BlockClick<'_>,
    phase: UsePhase,
    cancellation_result: &mut mod_api::InteractionResult,
    canceled: &mut bool,
) {
    // Only handle the initial phase when a player right-clicks a block
    if phase != UsePhase::ItemBeforeBlock {
        return;
    }

    // Check if the player is holding a block item that has a station
    let stack = match click.hand {
        mod_api::Hand::Main => &game.inventory[game.selected],
        mod_api::Hand::Off => &game.offhand,
    };

    if let Some(stack) = stack {
        let item = stack.item();
        if let Some(block) = item.to_block() {
            let block_id = block.registry_name().to_string();

            // Map block IDs to screen IDs
            let screen_id = match block_id.as_str() {
                "minecraft:crafting_table" => "minecraft:crafting_table",
                "minecraft:furnace" => "minecraft:furnace",
                "minecraft:blast_furnace" => "minecraft:blast_furnace",
                "minecraft:smoker" => "minecraft:smoker",
                "minecraft:anvil" => "minecraft:anvil",
                "minecraft:grindstone" => "minecraft:grindstone",
                "minecraft:stonecutter" => "minecraft:stonecutter",
                "minecraft:loom" => "minecraft:loom",
                "minecraft:cartography_table" => "minecraft:cartography_table",
                "minecraft:fletching_table" => "minecraft:fletching_table",
                "minecraft:smithing_table" => "minecraft:smithing_table",
                _ => return,
            };

            // Check if station is enabled
            if !mod_hands_on_vanilla::is_station_enabled(screen_id) {
                return; // Let vanilla handle it
            }

            // Cancel the vanilla block interaction to open our in-world station instead
            *cancellation_result = mod_api::InteractionResult::Pass;
            *canceled = true;

            // TODO: Open in-world station instead of vanilla screen
            // This requires:
            // 1. Raycast to get target block position (available in click.pos)
            // 2. Spawn a 3D block entity / station at that position
            // 3. Open custom in-world GUI
            log::info!("Hands-On Vanilla: Would open in-world station for {} at {:?}", screen_id, click.pos);
        }
    }
}