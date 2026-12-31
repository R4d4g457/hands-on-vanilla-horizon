// Mixin helper for checking if a station is enabled
// Called from horizon_client::game::player::Player::use_item (HEAD mixin)

fn station_check(player: &mut Player<'_>, item_stack: &mut ItemStack) {
    // Check if the item is a block that has a station
    let block = item_stack.item().to_block();
    if let Some(block) = block {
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

        // TODO: Open in-world station instead of vanilla screen
        // This requires:
        // 1. Raycast to get target block position
        // 2. Spawn a 3D block entity / station at that position
        // 3. Open custom in-world GUI
        log::info!("Hands-On Vanilla: Would open in-world station for {}", screen_id);
    }
}