use godot::classes::{Input, Node2D, PackedScene};
use godot::global::{randf, randf_range};
use godot::prelude::*;

use crate::core::autoload;
use crate::data::enemy_data::EnemyData;
use crate::enemies::enemy::Enemy;
use crate::world::player::Player;

/// TEMPORARY spawner values, replaced by SpawnDirector in step 5.
const TEMPORARY_SPAWN_INTERVAL: f64 = 0.7;
const TEMPORARY_SPAWN_DISTANCE: f32 = 280.0;

/// Owns the active enemies. All creation and removal goes through `spawn` and
/// `despawn` so a pool can replace instantiate/free later without touching the
/// rest of the code.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct EnemyManager {
    base: Base<Node2D>,

    enemies: Vec<Gd<Enemy>>,

    #[export]
    player: OnEditor<Gd<Player>>,

    #[export]
    enemy_scene: OnEditor<Gd<PackedScene>>,

    #[export]
    enemy_data: OnEditor<Gd<EnemyData>>,

    /// TEMPORARY until SpawnDirector (step 5).
    #[export]
    #[init(val = TEMPORARY_SPAWN_INTERVAL)]
    spawn_interval: f64,

    /// TEMPORARY until SpawnDirector (step 5).
    #[export]
    #[init(val = TEMPORARY_SPAWN_DISTANCE)]
    spawn_distance: f32,

    #[init(val = true)]
    spawning_enabled: bool,

    #[init(val = 0.0)]
    spawn_accumulator: f64,
}

#[godot_api]
impl EnemyManager {
    #[func]
    pub fn spawn(&mut self, data: Gd<EnemyData>, x: f32) {
        let Some(node) = self.enemy_scene.instantiate() else {
            godot_error!("EnemyManager: could not instantiate the enemy scene");
            return;
        };

        let Ok(mut enemy) = node.try_cast::<Enemy>() else {
            godot_error!("EnemyManager: enemy scene root must be an Enemy node");
            return;
        };

        let y_offset = randf_range(0.0, 3.0) as f32;
        enemy.bind_mut().setup(data, x, y_offset);

        self.base_mut().add_child(&enemy);
        self.enemies.push(enemy);
    }

    #[func]
    pub fn kill(&mut self, enemy: Gd<Enemy>) {
        let target = enemy.instance_id();
        let Some(index) = self
            .enemies
            .iter()
            .position(|active| active.instance_id() == target)
        else {
            return;
        };

        let mut enemy = self.enemies.remove(index);
        self.despawn(&mut enemy);
    }

    #[func]
    pub fn get_active_count(&self) -> i32 {
        self.enemies.len() as i32
    }

    #[func]
    pub fn set_spawning_enabled(&mut self, enabled: bool) {
        self.spawning_enabled = enabled;
        if !enabled {
            self.spawn_accumulator = 0.0;
        }
    }
}

#[godot_api]
impl INode2D for EnemyManager {
    fn process(&mut self, delta: f64) {
        if Input::singleton().is_action_just_pressed("debug_kill") {
            self.debug_kill_nearest();
        }

        // Read player values once, then drop the borrow before touching anything
        // that could want to bind the player mutably.
        let (player_x, player_facing, player_half_width) = {
            let player = self.player.bind();
            (player.get_x(), player.get_facing(), player.half_width)
        };

        for enemy in self.enemies.iter_mut() {
            enemy.bind_mut().tick(delta, player_x, player_facing);
        }

        // Contact. The player's i-frames decide whether a hit actually lands.
        for enemy in self.enemies.iter() {
            let (is_dead, enemy_x, enemy_half_width, contact_damage) = {
                let enemy = enemy.bind();
                (
                    enemy.is_dead(),
                    enemy.get_x(),
                    enemy.get_half_width(),
                    enemy.get_contact_damage(),
                )
            };

            if !is_dead && (enemy_x - player_x).abs() < enemy_half_width + player_half_width {
                self.player.bind_mut().take_damage(contact_damage);
            }
        }

        // Remove after the tick/contact loops, never inside them.
        let dead_enemies: Vec<Gd<Enemy>> = self
            .enemies
            .iter()
            .filter(|enemy| enemy.bind().is_dead())
            .cloned()
            .collect();

        for enemy in dead_enemies {
            self.kill(enemy);
        }

        if self.spawning_enabled && !self.player.bind().is_dead() && self.spawn_interval > 0.0 {
            self.spawn_accumulator += delta;

            while self.spawn_accumulator >= self.spawn_interval {
                self.spawn_accumulator -= self.spawn_interval;

                let data = (*self.enemy_data).clone();
                let side = if randf() < 0.5 { -1.0 } else { 1.0 };
                let x = player_x + side * self.spawn_distance;
                self.spawn(data, x);
            }
        }
    }
}

impl EnemyManager {
    fn despawn(&mut self, enemy: &mut Gd<Enemy>) {
        let (x, id) = {
            let enemy = enemy.bind();
            (enemy.get_x(), enemy.get_data_id())
        };

        autoload::run_state(&self.base()).bind_mut().register_kill();

        autoload::events(&self.base())
            .signals()
            .enemy_died()
            .emit(x, &id);

        enemy.queue_free();
    }

    fn debug_kill_nearest(&mut self) {
        let player_x = self.player.bind().get_x();

        let mut nearest: Option<(f32, Gd<Enemy>)> = None;
        for enemy in self.enemies.iter() {
            let distance = (enemy.bind().get_x() - player_x).abs();
            if nearest
                .as_ref()
                .map_or(true, |(best_distance, _)| distance < *best_distance)
            {
                nearest = Some((distance, enemy.clone()));
            }
        }

        if let Some((_, enemy)) = nearest {
            self.kill(enemy);
        }
    }
}
