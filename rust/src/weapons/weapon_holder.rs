use godot::classes::{Node2D, PackedScene};
use godot::prelude::*;

use crate::core::autoload;
use crate::weapons::weapon::Weapon;
use crate::world::player::Player;

/// Owns the runtime weapon children. It is a pure mirror of `RunState`'s
/// owned-weapons map: whenever `loadout_changed` arrives, it creates missing
/// weapons and updates existing levels. Running the sync twice is harmless.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct WeaponHolder {
    base: Base<Node2D>,

    #[export]
    weapon_scene: OnEditor<Gd<PackedScene>>,

    #[export]
    player: OnEditor<Gd<Player>>,
}

#[godot_api]
impl INode2D for WeaponHolder {
    fn ready(&mut self) {
        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .loadout_changed()
            .connect(move || {
                if let Ok(mut holder) = Gd::<WeaponHolder>::try_from_instance_id(instance_id) {
                    holder.bind_mut().on_loadout_changed();
                }
            });
    }
}

impl WeaponHolder {
    fn on_loadout_changed(&mut self) {
        let owned = {
            let state = autoload::run_state(&self.base());
            let state = state.bind();
            state.owned_weapons().clone()
        };

        for (id, level) in owned {
            self.sync_weapon(&id, level);
        }
    }

    fn sync_weapon(&mut self, id: &str, level: i32) {
        if self.update_existing(id, level) {
            return;
        }

        let Some(data) = autoload::upgrade_pool(&self.base()).bind().find_weapon(id) else {
            godot_warn!("WeaponHolder: no WeaponData assigned for weapon id \"{id}\"");
            return;
        };

        let Some(node) = self.weapon_scene.instantiate() else {
            godot_error!("WeaponHolder: could not instantiate the weapon scene");
            return;
        };
        let Ok(mut weapon) = node.try_cast::<Weapon>() else {
            godot_error!("WeaponHolder: weapon scene root must be a Weapon node");
            return;
        };

        weapon.bind_mut().setup(data, level, (*self.player).clone());
        self.base_mut().add_child(&weapon);
    }

    fn update_existing(&mut self, id: &str, level: i32) -> bool {
        let children = self.base().get_children();
        for node in children.iter_shared() {
            let Ok(mut weapon) = node.clone().try_cast::<Weapon>() else {
                continue;
            };
            if weapon.bind().get_weapon_id() == id {
                weapon.bind_mut().set_level(level);
                return true;
            }
        }

        false
    }
}
