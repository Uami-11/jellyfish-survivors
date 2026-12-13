use godot::classes::{Input, InputMap, Node2D, PackedScene};
use godot::global::{randf_range, randi_range};
use godot::prelude::*;

use crate::core::autoload;
use crate::data::enemy_data::{EnemyData, EnemyTier};
use crate::enemies::enemy::{AttackBox, Enemy};
use crate::world::player::Player;

pub const ENEMY_MANAGER_GROUP: &str = "enemy_manager";

#[derive(Clone, Copy, Debug)]
pub enum KnockbackMode {
    Direction(f32),
    AwayFrom(f32),
}

fn knockback_direction(mode: KnockbackMode, enemy_x: f32) -> f32 {
    match mode {
        KnockbackMode::Direction(dir) => dir,
        KnockbackMode::AwayFrom(center_x) => {
            let dir = (enemy_x - center_x).signum();
            if dir == 0.0 { 1.0 } else { dir }
        }
    }
}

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
        speed_multiplier: f32,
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

        let y_jitter = data.bind().y_jitter.max(0.0);
        let y_offset = randf_range(-(y_jitter as f64), y_jitter as f64) as f32;
        enemy.bind_mut().setup(
            data,
            x,
            y_offset,
            hp_multiplier,
            damage_multiplier,
            speed_multiplier,
        );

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

    pub fn nearest_x(&self, from_x: f32) -> Option<f32> {
        let mut best: Option<(f32, f32)> = None;

        for enemy in &self.enemies {
            let enemy = enemy.bind();
            if enemy.is_dead() {
                continue;
            }

            let x = enemy.get_x();
            let distance = (x - from_x).abs();
            if best.map_or(true, |(best_distance, _)| distance < best_distance) {
                best = Some((distance, x));
            }
        }

        best.map(|(_, x)| x)
    }

    pub fn random_in_view(&self, center_x: f32, half_range: f32, n: i32) -> Vec<f32> {
        let limit = n.max(0) as usize;
        if limit == 0 {
            return Vec::new();
        }

        let mut candidates: Vec<f32> = self
            .enemies
            .iter()
            .filter_map(|enemy| {
                let enemy = enemy.bind();
                if enemy.is_dead() || (enemy.get_x() - center_x).abs() > half_range {
                    None
                } else {
                    Some(enemy.get_x())
                }
            })
            .collect();

        for i in (1..candidates.len()).rev() {
            let j = randi_range(0, i as i64) as usize;
            candidates.swap(i, j);
        }
        candidates.truncate(limit);

        candidates
    }

    pub fn damage_in_range(
        &mut self,
        x1: f32,
        x2: f32,
        damage: f32,
        knockback: KnockbackMode,
        knockback_amount: f32,
    ) -> i32 {
        let (lo, hi) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };

        let mut hits = 0;
        let mut dead: Vec<Gd<Enemy>> = Vec::new();
        let mut damage_events: Vec<(f32, f32)> = Vec::new();

        for enemy in self.enemies.iter_mut() {
            let (x, half_width, is_dead) = {
                let enemy = enemy.bind();
                (enemy.get_x(), enemy.get_half_width(), enemy.is_dead())
            };

            if is_dead || x + half_width < lo || x - half_width > hi {
                continue;
            }

            hits += 1;

            let killed = {
                let mut enemy = enemy.bind_mut();
                enemy.apply_knockback(knockback_direction(knockback, x), knockback_amount);
                enemy.take_damage(damage)
            };

            damage_events.push((x, damage));
            if killed {
                dead.push(enemy.clone());
            }
        }

        for enemy in dead {
            self.kill(enemy);
        }

        let events = autoload::events(&self.base());
        for (x, amount) in damage_events {
            events.signals().damage_dealt().emit(x, amount);
        }

        hits
    }

    pub fn damage_in_range_unique(
        &mut self,
        x1: f32,
        x2: f32,
        damage: f32,
        knockback: KnockbackMode,
        knockback_amount: f32,
        hit_ids: &mut Vec<i64>,
        hit_cap: usize,
    ) -> i32 {
        let cap = hit_cap.max(1);
        if hit_ids.len() >= cap {
            return 0;
        }

        let (lo, hi) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };

        let mut hits = 0;
        let mut dead: Vec<Gd<Enemy>> = Vec::new();
        let mut damage_events: Vec<(f32, f32)> = Vec::new();

        for enemy in self.enemies.iter_mut() {
            let id = enemy.instance_id().to_i64();
            if hit_ids.contains(&id) {
                continue;
            }

            let (x, half_width, is_dead) = {
                let enemy = enemy.bind();
                (enemy.get_x(), enemy.get_half_width(), enemy.is_dead())
            };

            if is_dead || x + half_width < lo || x - half_width > hi {
                continue;
            }

            let killed = {
                let mut enemy = enemy.bind_mut();
                enemy.apply_knockback(knockback_direction(knockback, x), knockback_amount);
                enemy.take_damage(damage)
            };

            hit_ids.push(id);
            hits += 1;
            damage_events.push((x, damage));

            if killed {
                dead.push(enemy.clone());
            }
            if hit_ids.len() >= cap {
                break;
            }
        }

        for enemy in dead {
            self.kill(enemy);
        }

        let events = autoload::events(&self.base());
        for (x, amount) in damage_events {
            events.signals().damage_dealt().emit(x, amount);
        }

        hits
    }

    #[func]
    pub fn get_active_count(&self) -> i32 {
        self.enemies.len() as i32
    }

    pub fn count_tier(&self, tier: EnemyTier) -> i32 {
        self.enemies
            .iter()
            .filter(|enemy| {
                let enemy = enemy.bind();
                !enemy.is_dead() && enemy.get_tier() == tier
            })
            .count() as i32
    }

    fn debug_kill_target(&mut self) {
        let player_x = self.player.bind().get_x();
        let mut best: Option<(i32, f32, Gd<Enemy>)> = None;

        for enemy in &self.enemies {
            let (dead, tier, x) = {
                let enemy = enemy.bind();
                (enemy.is_dead(), enemy.get_tier(), enemy.get_x())
            };
            if dead {
                continue;
            }

            let rank = match tier {
                EnemyTier::Boss => 2,
                EnemyTier::MiniBoss => 1,
                EnemyTier::Normal => 0,
            };
            let distance = (x - player_x).abs();
            let better = best.as_ref().map_or(true, |(best_rank, best_distance, _)| {
                rank > *best_rank || (rank == *best_rank && distance < *best_distance)
            });
            if better {
                best = Some((rank, distance, enemy.clone()));
            }
        }

        let Some((_, _, enemy)) = best else {
            return;
        };

        let (label, tier) = {
            let enemy = enemy.bind();
            let label = enemy.get_data().map_or_else(
                || "unknown".to_string(),
                |data| data.bind().display_name.to_string(),
            );
            (label, enemy.get_tier())
        };
        godot_print!("debug_kill: {} ({:?})", label, tier);
        self.kill(enemy);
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
        if InputMap::singleton().has_action("debug_kill")
            && Input::singleton().is_action_just_pressed("debug_kill")
        {
            self.debug_kill_target();
        }

        let (player_x, player_facing, player_half_width) = {
            let player = self.player.bind();
            (player.get_x(), player.get_facing(), player.half_width)
        };

        let mut attack_boxes = Vec::<AttackBox>::new();
        for enemy in self.enemies.iter_mut() {
            enemy
                .bind_mut()
                .tick(delta, player_x, player_facing, &mut attack_boxes);
        }

        for attack in attack_boxes {
            let (x1, x2) = if attack.x1 <= attack.x2 {
                (attack.x1, attack.x2)
            } else {
                (attack.x2, attack.x1)
            };
            if player_x + player_half_width >= x1 && player_x - player_half_width <= x2 {
                self.player.bind_mut().take_damage(attack.damage);
            }
        }

        for enemy in self.enemies.iter() {
            let (is_dead, enemy_x, enemy_half_width, contact_damage) = {
                let enemy = enemy.bind();
                (
                    enemy.is_dead(),
                    enemy.get_x(),
                    enemy.get_half_width(),
                    enemy.current_contact_damage(),
                )
            };

            if !is_dead && (enemy_x - player_x).abs() < enemy_half_width + player_half_width {
                self.player.bind_mut().take_damage(contact_damage);
            }
        }

        let far_enemies: Vec<Gd<Enemy>> = self
            .enemies
            .iter()
            .filter(|enemy| {
                !enemy.bind().is_dead()
                    && enemy.bind().get_tier() == EnemyTier::Normal
                    && (enemy.bind().get_x() - player_x).abs() > 800.0
            })
            .cloned()
            .collect();

        for enemy in far_enemies {
            self.despawn_silent(enemy);
        }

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
            let (tier, heal_on_kill) = {
                let values = data.bind();
                (values.tier, values.heal_on_kill)
            };
            if heal_on_kill >= 1.0 {
                self.player.bind_mut().heal_full();
            } else if heal_on_kill > 0.0 {
                self.player.bind_mut().heal_max_hp_fraction(heal_on_kill);
            }
            if tier == EnemyTier::Boss {
                autoload::events(&self.base())
                    .signals()
                    .shake_requested()
                    .emit(8.0, 1.0);
            }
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
