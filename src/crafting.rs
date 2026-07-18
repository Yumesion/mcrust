use crate::item::{ItemId, ItemStack};
use crate::registry::Registry;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    /// Shapeless or shaped pattern using item names; empty string = air
    pub pattern: Vec<String>,
    pub width: u8,
    pub height: u8,
    pub result: String,
    pub result_count: u8,
}

pub fn match_grid(grid: &[ItemStack], width: usize, registry: &Registry) -> Option<ItemStack> {
    for recipe in &registry.recipes {
        if try_match(grid, width, recipe, registry) {
            let id = registry.item_by_name(&recipe.result)?;
            return Some(ItemStack::new(id, recipe.result_count));
        }
    }
    None
}

fn try_match(grid: &[ItemStack], width: usize, recipe: &Recipe, registry: &Registry) -> bool {
    let rw = recipe.width as usize;
    let rh = recipe.height as usize;
    let gh = grid.len() / width;
    if rw > width || rh > gh {
        return false;
    }

    for ox in 0..=(width - rw) {
        for oy in 0..=(gh - rh) {
            if matches_at(grid, width, recipe, registry, ox, oy) {
                // Ensure outside recipe is air
                let mut ok = true;
                for y in 0..gh {
                    for x in 0..width {
                        let in_recipe = x >= ox && x < ox + rw && y >= oy && y < oy + rh;
                        if !in_recipe && !grid[y * width + x].is_empty() {
                            ok = false;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
    }
    false
}

fn matches_at(
    grid: &[ItemStack],
    width: usize,
    recipe: &Recipe,
    registry: &Registry,
    ox: usize,
    oy: usize,
) -> bool {
    let rw = recipe.width as usize;
    for dy in 0..recipe.height as usize {
        for dx in 0..rw {
            let want_name = &recipe.pattern[dy * rw + dx];
            let got = grid[(oy + dy) * width + (ox + dx)];
            if want_name.is_empty() || want_name == "air" {
                if !got.is_empty() {
                    return false;
                }
            } else {
                let want = registry.item_by_name(want_name);
                match want {
                    Some(id) if got.id == id && !got.is_empty() => {}
                    _ => return false,
                }
            }
        }
    }
    true
}

pub fn consume_craft_grid(grid: &mut [ItemStack]) {
    for slot in grid.iter_mut() {
        if !slot.is_empty() {
            slot.count -= 1;
            if slot.count == 0 {
                *slot = ItemStack::empty();
            }
        }
    }
}

pub fn smelt_result(input: ItemId) -> Option<(ItemId, u8)> {
    match input {
        ItemId::IronOre => Some((ItemId::IronIngot, 1)),
        ItemId::GoldOre => Some((ItemId::GoldIngot, 1)),
        ItemId::Cobblestone | ItemId::Stone => Some((ItemId::Stone, 1)),
        ItemId::Sand => Some((ItemId::Glass, 1)),
        ItemId::Wood => Some((ItemId::Coal, 1)),
        ItemId::RawBeef => Some((ItemId::CookedBeef, 1)),
        ItemId::RawPorkchop => Some((ItemId::CookedPorkchop, 1)),
        ItemId::RawChicken => Some((ItemId::CookedChicken, 1)),
        ItemId::RawRabbit => Some((ItemId::CookedRabbit, 1)),
        ItemId::Potato => Some((ItemId::BakedPotato, 1)),
        ItemId::Clay => Some((ItemId::Bricks, 1)),
        ItemId::AncientDebris => Some((ItemId::NetheriteScrap, 1)),
        ItemId::CopperOre => Some((ItemId::CopperIngot, 1)),
        ItemId::LapisOre => Some((ItemId::LapisLazuli, 1)),
        _ => None,
    }
}

pub fn is_fuel(id: ItemId) -> bool {
    matches!(id, ItemId::Coal | ItemId::Wood | ItemId::Planks | ItemId::Stick)
}
