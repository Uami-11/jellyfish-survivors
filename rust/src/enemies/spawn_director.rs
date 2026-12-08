use godot::classes::Node;
use godot::global::randf;
use godot::prelude::*;

use crate::core::{autoload, curves};
use crate::data::enemy_data::EnemyData;
use crate::enemies::enemy_manager::EnemyManager;
use crate::world::player::Player;

const OPENING_DISTANCE: f32 = 140.0;
const FLOOR_INTERVAL: f64 = 0.3;
const INTRO_RAMP_SECONDS: f64 = 30.0;
const BUDGET_HORIZON_SECONDS: f64 = 5.0;
const MAX_SPAWNS_PER_FRAME: i32 = 4;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct SpawnDirector {
    base: Base<Node>,

    #[export]
    manager: OnEditor<Gd<EnemyManager>>,

    #[export]
    player: OnEditor<Gd<Player>>,

    #[export]
    #[init(val = Array::new())]
    roster: Array<Gd<EnemyData>>,

    #[export]
    #[init(val = 200)]
    enemy_cap: i32,

    #[export]
    #[init(val = 300.0)]
    spawn_margin: f32,

    #[export]
    #[init(val = 0.8)]
    spawn_rate_base: f64,

    #[export]
    #[init(val = 0.7)]
    spawn_rate_linear: f64,

    #[export]
    #[init(val = 0.06)]
    spawn_rate_quadratic: f64,

    #[init(val = 0.0)]
    budget: f64,

    #[init(val = 0.0)]
    floor_timer: f64,

    #[init(val = 0.0)]
    debug_timer: f64,

    #[init(val = true)]
    next_side_left: bool,

    #[init(val = false)]
    opening_spawned: bool,
}

#[godot_api]
impl INode for SpawnDirector {
    fn ready(&mut self) {
        self.spawn_opening_pair();
    }

    fn process(&mut self, delta: f64) {
        let run_state = autoload::run_state(&self.base());
        let (running, minutes) = {
            let state = run_state.bind();
            (state.is_running(), state.elapsed_minutes())
        };
        if !running {
            return;
        }

        if !self.opening_spawned {
            self.spawn_opening_pair();
        }

        let rate = if self.spawn_rate_base == 0.8
            && self.spawn_rate_linear == 0.7
            && self.spawn_rate_quadratic == 0.06
        {
            curves::spawn_rate(minutes)
        } else {
            curves::spawn_rate_with_coefficients(
                minutes,
                self.spawn_rate_base,
                self.spawn_rate_linear,
                self.spawn_rate_quadratic,
            )
        };
        self.budget = (self.budget + rate * delta).min(rate * BUDGET_HORIZON_SECONDS);
        self.floor_timer += delta;
        self.debug_timer += delta;

        let (player_x, dead) = {
            let player = self.player.bind();
            (player.get_x(), player.is_dead())
        };
        if dead {
            return;
        }

        let active = self.manager.bind().get_active_count();
        if active < self.enemy_cap {
            self.spawn_budget_enemies(minutes, player_x);

            let active = self.manager.bind().get_active_count();
            if active < curves::min_enemies(minutes) && self.floor_timer >= FLOOR_INTERVAL {
                if self.spawn_floor_enemy(minutes, player_x) {
                    self.floor_timer = 0.0;
                }
            }
        }

        if self.debug_timer >= 10.0 {
            self.debug_timer -= 10.0;
            let state = run_state.bind();
            godot_print!(
                "director: time={:.0}s active={} rate={:.2}/s hp={:.2} level={} honey={}",
                state.get_elapsed_time(),
                self.manager.bind().get_active_count(),
                rate,
                curves::hp_mult(minutes),
                state.get_level(),
                state.get_honey_total()
            );
        }
    }
}

impl SpawnDirector {
    fn spawn_opening_pair(&mut self) {
        if self.opening_spawned || self.roster.is_empty() {
            return;
        }

        let Some(data) = self.floor_data(0.0) else {
            godot_warn!("SpawnDirector: roster has no enemy unlocked at time zero");
            return;
        };

        let hp_multiplier = curves::hp_mult(0.0);
        let damage_multiplier = curves::damage_mult(0.0);
        let player_x = self.player.bind().get_x();
        let left_spawned = self.manager.bind_mut().spawn(
            data.clone(),
            player_x - OPENING_DISTANCE,
            hp_multiplier,
            damage_multiplier,
        );
        let right_spawned = self.manager.bind_mut().spawn(
            data,
            player_x + OPENING_DISTANCE,
            hp_multiplier,
            damage_multiplier,
        );
        self.opening_spawned = left_spawned || right_spawned;
        self.next_side_left = true;
    }

    fn spawn_budget_enemies(&mut self, minutes: f64, player_x: f32) {
        let elapsed = minutes * 60.0;
        for _ in 0..MAX_SPAWNS_PER_FRAME {
            let Some((data, cost)) = self.pick_candidate(elapsed) else {
                break;
            };
            let side = self.choose_side(elapsed, player_x);
            let spawned = self.manager.bind_mut().spawn(
                data,
                player_x + side * self.spawn_margin,
                curves::hp_mult(minutes),
                curves::damage_mult(minutes),
            );
            if !spawned {
                break;
            }
            self.budget -= cost;
            if elapsed < 20.0 {
                self.next_side_left = !self.next_side_left;
            }
        }
    }

    fn spawn_floor_enemy(&mut self, minutes: f64, player_x: f32) -> bool {
        let elapsed = minutes * 60.0;
        let Some(data) = self.floor_data(elapsed) else {
            return false;
        };
        let side = self.choose_side(elapsed, player_x);
        let spawned = self.manager.bind_mut().spawn(
            data,
            player_x + side * self.spawn_margin,
            curves::hp_mult(minutes),
            curves::damage_mult(minutes),
        );
        if spawned && elapsed < 20.0 {
            self.next_side_left = !self.next_side_left;
        }
        spawned
    }

    fn floor_data(&self, elapsed: f64) -> Option<Gd<EnemyData>> {
        self.roster
            .iter_shared()
            .filter(|data| data.bind().unlock_time <= elapsed)
            .min_by(|a, b| a.bind().threat_cost.total_cmp(&b.bind().threat_cost))
    }

    fn pick_candidate(&self, elapsed: f64) -> Option<(Gd<EnemyData>, f64)> {
        let mut candidates = Vec::new();
        let mut total_weight = 0.0;

        for data in self.roster.iter_shared() {
            let (cost, weight) = {
                let values = data.bind();
                let cost = values.threat_cost.max(0.0) as f64;
                if values.unlock_time > elapsed || cost > self.budget || cost <= 0.0 {
                    continue;
                }

                let ramp = ((elapsed - values.unlock_time) / INTRO_RAMP_SECONDS).clamp(0.0, 1.0);
                (cost, values.spawn_weight.max(0.0) as f64 * ramp)
            };
            if weight <= 0.0 {
                continue;
            }

            total_weight += weight;
            candidates.push((data, cost, weight));
        }

        if candidates.is_empty() || total_weight <= 0.0 {
            return None;
        }

        let mut roll = randf() as f64 * total_weight;
        for (data, cost, weight) in candidates {
            roll -= weight;
            if roll <= 0.0 {
                return Some((data, cost));
            }
        }
        None
    }

    fn choose_side(&mut self, elapsed: f64, player_x: f32) -> f32 {
        if elapsed < 20.0 {
            return if self.next_side_left { -1.0 } else { 1.0 };
        }

        let counts = self.manager.bind().get_side_counts(player_x);
        if counts.x < counts.y {
            -1.0
        } else if counts.y < counts.x {
            1.0
        } else if randf() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}
