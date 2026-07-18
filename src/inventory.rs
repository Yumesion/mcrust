use crate::item::{ItemId, ItemStack};
use serde::{Deserialize, Serialize};

pub const INV_SIZE: usize = 36;
pub const HOTBAR_SIZE: usize = 9;
pub const CRAFT_2: usize = 4;
pub const CRAFT_3: usize = 9;

#[derive(Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: Vec<ItemStack>,
    pub selected: usize,
    pub craft2: Vec<ItemStack>,
    pub craft3: Vec<ItemStack>,
    pub craft_result: ItemStack,
    pub furnace_input: ItemStack,
    pub furnace_fuel: ItemStack,
    pub furnace_output: ItemStack,
    /// Item tenu par le curseur (style MC)
    #[serde(default)]
    pub cursor: ItemStack,
    /// Armure : 0 casque, 1 plastron, 2 jambières, 3 bottes
    #[serde(default)]
    pub armor: [ItemStack; 4],
}

impl Default for Inventory {
    fn default() -> Self {
        let mut slots = vec![ItemStack::empty(); INV_SIZE];
        slots[0] = ItemStack::new(ItemId::WoodenPickaxe, 1);
        slots[1] = ItemStack::new(ItemId::WoodenAxe, 1);
        slots[2] = ItemStack::new(ItemId::WoodenShovel, 1);
        slots[3] = ItemStack::new(ItemId::WoodenHoe, 1);
        slots[4] = ItemStack::new(ItemId::Bread, 8);
        slots[5] = ItemStack::new(ItemId::Seeds, 16);
        slots[6] = ItemStack::new(ItemId::Wheat, 8);
        slots[7] = ItemStack::new(ItemId::SugarCane, 8);
        slots[8] = ItemStack::new(ItemId::CraftingTable, 1);
        Self {
            slots,
            selected: 0,
            craft2: vec![ItemStack::empty(); CRAFT_2],
            craft3: vec![ItemStack::empty(); CRAFT_3],
            craft_result: ItemStack::empty(),
            furnace_input: ItemStack::empty(),
            furnace_fuel: ItemStack::empty(),
            furnace_output: ItemStack::empty(),
            cursor: ItemStack::empty(),
            armor: [ItemStack::empty(); 4],
        }
    }
}

impl Inventory {
    pub fn selected_stack(&self) -> ItemStack {
        self.slots[self.selected.min(self.slots.len() - 1)]
    }

    pub fn selected_mut(&mut self) -> &mut ItemStack {
        let i = self.selected.min(self.slots.len() - 1);
        &mut self.slots[i]
    }

    pub fn swap_with_selected_craft2(&mut self, i: usize) {
        self.swap_cursor_craft2(i);
    }

    pub fn swap_with_selected_craft3(&mut self, i: usize) {
        self.swap_cursor_craft3(i);
    }

    pub fn swap_furnace_input(&mut self) {
        let tmp = self.cursor;
        self.cursor = self.furnace_input;
        self.furnace_input = tmp;
    }

    pub fn swap_furnace_fuel(&mut self) {
        let tmp = self.cursor;
        self.cursor = self.furnace_fuel;
        self.furnace_fuel = tmp;
    }

    pub fn add_item(&mut self, id: ItemId, mut count: u8) -> u8 {
        if id == ItemId::Air || count == 0 {
            return 0;
        }
        let max = id.max_stack();
        for slot in self.slots.iter_mut() {
            if slot.id == id && slot.count < max {
                let space = max - slot.count;
                let add = count.min(space);
                slot.count += add;
                count -= add;
                if count == 0 {
                    return 0;
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if slot.is_empty() {
                let add = count.min(max);
                *slot = ItemStack::new(id, add);
                count -= add;
                if count == 0 {
                    return 0;
                }
            }
        }
        count
    }

    pub fn consume_selected(&mut self, amount: u8) -> bool {
        let slot = self.selected_mut();
        if slot.count < amount {
            return false;
        }
        slot.count -= amount;
        if slot.count == 0 {
            *slot = ItemStack::empty();
        }
        true
    }

    pub fn swap_with_selected(&mut self, i: usize) {
        if i >= self.slots.len() {
            return;
        }
        // Curseur inventaire MC : échange avec cursor
        let tmp = self.cursor;
        self.cursor = self.slots[i];
        self.slots[i] = tmp;
        if !self.slots[i].is_empty() {
            self.selected = i.min(8); // keep hotbar select sensible
        }
    }

    pub fn swap_cursor_craft2(&mut self, i: usize) {
        if i < self.craft2.len() {
            let tmp = self.cursor;
            self.cursor = self.craft2[i];
            self.craft2[i] = tmp;
        }
    }

    pub fn swap_cursor_craft3(&mut self, i: usize) {
        if i < self.craft3.len() {
            let tmp = self.cursor;
            self.cursor = self.craft3[i];
            self.craft3[i] = tmp;
        }
    }

    pub fn damage_selected_tool(&mut self) {
        let slot = self.selected_mut();
        if !(slot.id.is_pickaxe()
            || slot.id.is_axe()
            || slot.id.is_shovel()
            || slot.id.is_hoe()
            || slot.id.is_sword()
            || slot.id == ItemId::FlintAndSteel
            || slot.id == ItemId::Bow
            || slot.id == ItemId::Shears)
        {
            return;
        }
        if slot.durability > 0 {
            slot.durability -= 1;
        }
        if slot.durability == 0 {
            *slot = ItemStack::empty();
        }
    }

    pub fn total_armor_points(&self) -> f32 {
        self.armor.iter().map(|s| s.id.armor_points()).sum()
    }

    pub fn swap_armor(&mut self, slot: usize) {
        if slot >= 4 {
            return;
        }
        if !self.cursor.is_empty() {
            if self.cursor.id.armor_slot() != Some(slot) {
                return;
            }
        }
        let tmp = self.cursor;
        self.cursor = self.armor[slot];
        self.armor[slot] = tmp;
    }

    /// Usure armure quand on prend des dégâts.
    pub fn damage_armor(&mut self) {
        for piece in &mut self.armor {
            if piece.is_empty() || !piece.id.is_armor() {
                continue;
            }
            if piece.durability > 0 {
                piece.durability = piece.durability.saturating_sub(1);
            }
            if piece.durability == 0 {
                *piece = ItemStack::empty();
            }
        }
    }

    pub fn find_item_count(&self, id: ItemId) -> u8 {
        self.slots
            .iter()
            .filter(|s| s.id == id)
            .map(|s| s.count)
            .sum()
    }

    pub fn consume_item(&mut self, id: ItemId, amount: u8) -> bool {
        let mut left = amount;
        for slot in self.slots.iter_mut() {
            if slot.id != id || slot.is_empty() {
                continue;
            }
            let take = left.min(slot.count);
            slot.count -= take;
            left -= take;
            if slot.count == 0 {
                *slot = ItemStack::empty();
            }
            if left == 0 {
                return true;
            }
        }
        false
    }
}
