use godot::classes::object::ConnectFlags;
use godot::classes::{Input, Node2D};
use godot::prelude::*;

use crate::core::autoload;
use crate::enemies::enemy_manager::EnemyManager;

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct GameWorld {
    base: Base<Node2D>,

    #[export]
    manager: OnEditor<Gd<EnemyManager>>,

    #[init(val = false)]
    game_over: bool,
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

        events.signals().loadout_changed().emit();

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
        if self.game_over {
            if Input::singleton().is_action_just_pressed("restart_run") {
                self.base().get_tree().reload_current_scene();
            }
            return;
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

        let values = data.bind();
        let endless = autoload::run_state(&self.base()).bind().is_endless();
        if !endless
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
        let mut run_state = autoload::run_state(&self.base());
        let mut state = run_state.bind_mut();
        state.start_endless();
        state.set_running(true);
    }
}
