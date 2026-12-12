use godot::classes::object::ConnectFlags;
use godot::classes::{Input, InputMap, Node2D};
use godot::prelude::*;

use crate::core::autoload;
use crate::enemies::enemy_manager::EnemyManager;

/// Top-level gameplay glue. Later steps hang waves and meta flow off this.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct GameWorld {
    base: Base<Node2D>,

    /// Assign the EnemyManager node in the inspector.
    #[export]
    manager: OnEditor<Gd<EnemyManager>>,

    #[init(val = false)]
    game_over: bool,
}

#[godot_api]
impl INode2D for GameWorld {
    fn ready(&mut self) {
        autoload::run_state(&self.base()).bind_mut().reset();

        let starter = {
            let pool = autoload::upgrade_pool(&self.base());
            let pool = pool.bind();
            let configured = pool.starter_id();
            if configured.is_empty() {
                pool.first_weapon_id().unwrap_or_default()
            } else {
                configured
            }
        };

        if starter.is_empty() {
            godot_warn!("GameWorld: UpgradePoolGlobal has no starter weapon");
        } else {
            autoload::run_state(&self.base())
                .bind_mut()
                .add_weapon_level(&starter);
        }

        let events = autoload::events(&self.base());
        // The holder's ready() runs before this because it is a child, so it is
        // already listening. Fill the starter weapon in immediately.
        events.signals().loadout_changed().emit();

        // Temporary debug listener for the death path. Bound to this GameWorld so
        // it is removed automatically when the scene reloads.
        let instance_id = self.base().instance_id();
        events.signals().enemy_died().connect(move |x, data| {
            if let Ok(mut world) = Gd::<GameWorld>::try_from_instance_id(instance_id) {
                world.bind_mut().on_enemy_died(x, data);
            }
        });

        // Deferred: player_died is emitted from inside EnemyManager::process,
        // so binding the manager immediately here would panic.
        let instance_id = self.base().instance_id();
        events
            .signals()
            .player_died()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move || {
                if let Ok(mut world) = Gd::<GameWorld>::try_from_instance_id(instance_id) {
                    world.bind_mut().on_player_died();
                }
            });
    }

    fn process(&mut self, delta: f64) {
        if self.game_over {
            if Input::singleton().is_action_just_pressed("restart_run") {
                self.base().get_tree().reload_current_scene();
            }
            return;
        }

        // TODO(step 7 debug): remove once the upgrade flow is tuned.
        if InputMap::singleton().has_action("debug_honey")
            && Input::singleton().is_action_just_pressed("debug_honey")
        {
            autoload::run_state(&self.base()).bind_mut().add_xp(500);
        }

        if autoload::run_state(&self.base()).bind().is_running() {
            autoload::run_state(&self.base()).bind_mut().tick(delta);
        }
    }
}

impl GameWorld {
    fn on_enemy_died(&mut self, x: f32, data: Gd<crate::data::enemy_data::EnemyData>) {
        let kills = autoload::run_state(&self.base()).bind().get_kill_count();
        godot_print!("enemy_died: x={x:.1}, id={}, kills={kills}", data.bind().id);
    }

    fn on_player_died(&mut self) {
        if self.game_over {
            return;
        }
        self.game_over = true;
        autoload::run_state(&self.base())
            .bind_mut()
            .set_running(false);

        let elapsed = autoload::run_state(&self.base()).bind().get_elapsed_time();

        godot_print!("Player died after {elapsed:.2}s");
    }
}
