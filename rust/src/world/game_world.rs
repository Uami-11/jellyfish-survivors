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

    #[init(val = -1)]
    debug_sfx_index: i32,

    #[init(val = 0.0)]
    debug_sfx_timer: f32,

    #[init(val = false)]
    debug_intensity: bool,

    #[init(val = false)]
    endless_mode: bool,
}

#[godot_api]
impl INode2D for GameWorld {
    fn ready(&mut self) {
        autoload::run_state(&self.base()).bind_mut().reset();
        autoload::events(&self.base())
            .signals()
            .music_requested()
            .emit(&StringName::from("world"), 0.75);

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

        // Deferred because enemy_died is emitted from EnemyManager::process().
        let instance_id = self.base().instance_id();
        events
            .signals()
            .enemy_died()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move |x, data| {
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

        let instance_id = self.base().instance_id();
        events.signals().endless_mode_started().connect(move || {
            if let Ok(mut world) = Gd::<GameWorld>::try_from_instance_id(instance_id) {
                world.bind_mut().on_endless_mode_started();
            }
        });
    }

    fn process(&mut self, delta: f64) {
        self.process_debug(delta as f32);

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
    fn process_debug(&mut self, delta: f32) {
        let input = Input::singleton();
        if input.is_action_just_pressed("debug_shake") {
            autoload::events(&self.base())
                .signals()
                .shake_requested()
                .emit(4.0, 0.4);
        }

        if input.is_action_just_pressed("debug_sfx") {
            self.debug_sfx_index = 0;
            self.debug_sfx_timer = 0.0;
        }

        if self.debug_sfx_index >= 0 {
            self.debug_sfx_timer -= delta;
            if self.debug_sfx_timer <= 0.0 {
                const IDS: [&str; 6] = ["slash", "heart", "shuriken", "burst", "explosion", "beam"];
                if let Some(id) = IDS.get(self.debug_sfx_index as usize) {
                    autoload::events(&self.base())
                        .signals()
                        .sfx_requested()
                        .emit(&StringName::from(*id));
                    self.debug_sfx_index += 1;
                    self.debug_sfx_timer = 0.3;
                } else {
                    self.debug_sfx_index = -1;
                }
            }
        }

        if input.is_action_just_pressed("debug_music_intensity") {
            self.debug_intensity = !self.debug_intensity;
            autoload::events(&self.base())
                .signals()
                .music_intensity()
                .emit(if self.debug_intensity { 1.0 } else { 0.0 }, 0.5);
        }
    }

    fn on_enemy_died(&mut self, x: f32, data: Gd<crate::data::enemy_data::EnemyData>) {
        let kills = autoload::run_state(&self.base()).bind().get_kill_count();
        godot_print!("enemy_died: x={x:.1}, id={}, kills={kills}", data.bind().id);

        let values = data.bind();
        if !self.endless_mode
            && values.tier == crate::data::enemy_data::EnemyTier::Boss
            && values.id == StringName::from("boss_human")
        {
            drop(values);
            autoload::run_state(&self.base())
                .bind_mut()
                .set_running(false);
            autoload::events(&self.base()).signals().run_won().emit();
        }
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

    fn on_endless_mode_started(&mut self) {
        self.endless_mode = true;
        autoload::run_state(&self.base())
            .bind_mut()
            .set_running(true);
    }
}
