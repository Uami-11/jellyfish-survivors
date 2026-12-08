use godot::classes::{Node2D, PackedScene};
use godot::global::randf_range;
use godot::prelude::*;

use crate::core::autoload;
use crate::data::enemy_data::EnemyData;
use crate::enemies::enemy::Enemy;
use crate::world::player::Player;

/// Group that lets weapons find the manager without a hard-wired path.
pub const ENEMY_MANAGER_GROUP: &str = "enemy_manager";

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

    /// Legacy editor slot retained for scene compatibility. SpawnDirector owns
    /// roster selection now; this field is no longer read by the manager.
    #[export]
    enemy_data: OnEditor<Gd<EnemyData>>,

    #[export]
    #[init(val = 200)]
    pub max_enemies: i32,
}

#[godot_api]
impl EnemyManager {
    #[func]
    pub fn spawn(
        &mut self,
        data: Gd<EnemyData>,
        x: f32,
        hp_multiplier: f32,
        damage_multiplier: f32,
    ) -> bool {
        if self.enemies.len() as i32 >= self.max_enemies.max(0) {
            return false;
        }

        let Some(node) = self.enemy_scene.instantiate() else {
            godot_error!("EnemyManager: could not instantiate the enemy scene");
            return false;
        };

        let Ok(mut enemy) = node.try_cast::<Enemy>() else {
            godot_error!("EnemyManager: enemy scene root must be an Enemy node");
            return false;
        };

        let y_offset = randf_range(0.0, 3.0) as f32;
        enemy
            .bind_mut()
            .setup(data, x, y_offset, hp_multiplier, damage_multiplier);

        self.base_mut().add_child(&enemy);
        self.enemies.push(enemy);
        true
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

    /// Damage every enemy whose body overlaps `[x1, x2]` and return how many
    /// were hit. Dead enemies are collected first, then removed through `kill`.
    #[func]
    pub fn damage_in_range(
        &mut self,
        x1: f32,
        x2: f32,
        damage: f32,
        knockback_dir: f32,
        knockback_amount: f32,
    ) -> i32 {
        let (lo, hi) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };

        let mut hits = 0;
        let mut dead: Vec<Gd<Enemy>> = Vec::new();

        for enemy in self.enemies.iter_mut() {
            let (x, half_width, is_dead) = {
                let enemy = enemy.bind();
                (enemy.get_x(), enemy.get_half_width(), enemy.is_dead())
            };

            // Use the full body extent so an edge inside the swing still counts.
            if is_dead || x + half_width < lo || x - half_width > hi {
                continue;
            }

            hits += 1;

            let killed = {
                let mut enemy = enemy.bind_mut();
                enemy.apply_knockback(knockback_dir, knockback_amount);
                enemy.take_damage(damage)
            };

            if killed {
                dead.push(enemy.clone());
            }
        }

        for enemy in dead {
            self.kill(enemy);
        }

        hits
    }

    #[func]
    pub fn get_active_count(&self) -> i32 {
        self.enemies.len() as i32
    }

    #[func]
    pub fn get_side_counts(&self, player_x: f32) -> Vector2i {
        let mut left = 0;
        let mut right = 0;
        for enemy in &self.enemies {
            if enemy.bind().get_x() < player_x {
                left += 1;
            } else {
                right += 1;
            }
        }
        Vector2i::new(left, right)
    }
}

#[godot_api]
impl INode2D for EnemyManager {
    fn ready(&mut self) {
        self.base_mut().add_to_group(ENEMY_MANAGER_GROUP);
    }

    fn process(&mut self, delta: f64) {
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

        // Remove enemies stranded far from the player without rewarding them.
        let far_enemies: Vec<Gd<Enemy>> = self
            .enemies
            .iter()
            .filter(|enemy| {
                !enemy.bind().is_dead() && (enemy.bind().get_x() - player_x).abs() > 800.0
            })
            .cloned()
            .collect();

        for enemy in far_enemies {
            self.despawn_silent(enemy);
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
    }
}

impl EnemyManager {
    fn despawn(&mut self, enemy: &mut Gd<Enemy>) {
        let (x, data) = {
            let enemy = enemy.bind();
            (enemy.get_x(), enemy.get_data())
        };

        autoload::run_state(&self.base()).bind_mut().register_kill();

        if let Some(data) = data {
            autoload::events(&self.base())
                .signals()
                .enemy_died()
                .emit(x, &data);
        }

        enemy.queue_free();
    }

    fn despawn_silent(&mut self, enemy: Gd<Enemy>) {
        let target = enemy.instance_id();
        let Some(index) = self
            .enemies
            .iter()
            .position(|active| active.instance_id() == target)
        else {
            return;
        };

        let mut enemy = self.enemies.remove(index);
        enemy.queue_free();
    }
}
