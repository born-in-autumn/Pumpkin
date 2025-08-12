use std::{ sync::{ Arc, Mutex} };
use async_trait::async_trait;
use pumpkin_world::{  inventory::Inventory, item::ItemStack };

use crate::{
    screen_handler::{ ScreenHandler, ScreenHandlerBehaviour },
};


struct CommandBlockScreenHandler {
    // Fields for the command block screen handler
    command_data: Arc<Mutex<CommandBlockData>>,
    pub inventory: Arc<dyn Inventory>,
    behaviour:ScreenHandlerBehaviour
}

impl CommandBlockScreenHandler {
    fn new(sync_id: u8, command_data: Arc<Mutex<String>>, inventory: Arc<dyn Inventory>) -> Self {
        let mut handler = Self {
            behaviour: ScreenHandlerBehaviour::new(
                sync_id,
                Some(pumpkin_data::screen::WindowType::Generic9x3),
            ),
            command_data: Arc::new(Mutex::new(CommandBlockData::default())),
            inventory,
        };
        handler.add_inventory_slots();
        let player_inventory: Arc<dyn Inventory> = player_inventory.clone();
        handler.add_player_slots(&player_inventory);

        handler
    }
}

#[async_trait]
impl ScreenHandler for CommandBlockScreenHandler {
    async fn on_closed(&mut self, player: &dyn InventoryPlayer) {
        self.default_on_closed(player).await;
        //TODO: self.inventory.on_closed(player).await;
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn get_behaviour(&self) -> &ScreenHandlerBehaviour {
        &self.behaviour
    }

    fn get_behaviour_mut(&mut self) -> &mut ScreenHandlerBehaviour {
        &mut self.behaviour
    }

    async fn quick_move(&mut self, _player: &dyn InventoryPlayer, slot_index: i32) -> ItemStack {
        const FUEL_SLOT: i32 = 1;

        let mut stack_left = ItemStack::EMPTY.clone();
        let slot = self.get_behaviour().slots[slot_index as usize].clone();

        if !slot.has_stack().await {
            return stack_left;
        }

        let slot_stack = slot.get_stack().await;
        let mut stack = slot_stack.lock().await;
        stack_left = stack.clone();

        let success = if slot_index < 3 {
            self.insert_item(&mut stack, 3, self.get_behaviour().slots.len() as i32, true)
                .await
        } else if is_fuel(stack.item.id) {
            self.insert_item(&mut stack, FUEL_SLOT, 3, false).await
        } else {
            self.insert_item(&mut stack, 0, 3, false).await
        };

        if !success {
            return ItemStack::EMPTY.clone();
        }

        if stack.is_empty() {
            drop(stack);
            slot.set_stack(ItemStack::EMPTY.clone()).await;
        } else {
            slot.mark_dirty().await;
        }

        stack_left
    }
}
