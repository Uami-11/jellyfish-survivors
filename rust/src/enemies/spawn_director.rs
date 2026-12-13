use godot::classes::Node;
use godot::global::randf;
use godot::prelude::*;

use crate::core::{autoload, curves};
use crate::data::enemy_data::{EnemyData, EnemyTier};
use crate::enemies::enemy_manager::EnemyManager;
use crate::world::player::Player;

const OPENING_DISTANCE: f32 = 140.0;
const FLOOR_INTERVAL: f64 = 0.3;
const INTRO_RAMP_SECONDS: f64 = 30.0;
const BUDGET_HORIZON_SECONDS: f64 = 5.0;
const MAX_SPAWNS_PER_FRAME: i32 = 4;

struct PendingSpawn {
    data: Gd<EnemyData>,
    cost: f64,
    pack_size: i32,
}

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
    car_data: OnEditor<Gd<EnemyData>>,

    #[export]
    boss_data: OnEditor<Gd<EnemyData>>,

    #[export]
    #[init(val = 90.0)]
    car_first_time: f64,

    #[export]
    #[init(val = 75.0)]
    car_interval: f64,

    #[export]
    #[init(val = 660.0)]
    boss_first_time: f64,

    #[export]
    #[init(val = 180.0)]
    boss_interval: f64,

    #[export]
    #[init(val = 960.0)]
    boss_recurring_start: f64,

    #[export]
    #[init(val = 960.0)]
    spawn_variety_time: f64,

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

    #[init(val = 90.0)]
    next_car_time: f64,

    #[init(val = 660.0)]
    next_boss_time: f64,

    #[init(val = false)]
    recurring_bosses_started: bool,

    pending_spawn: Option<PendingSpawn>,

    #[init(val = 0)]
    car_spawns: i32,

    #[init(val = 0)]
    boss_spawns: i32,

    #[init(val = 0)]
    previous_car_count: i32,
}

#[godot_api]
impl INode for SpawnDirector {
    fn ready(&mut self) {
        self.next_car_time = self.car_first_time;
        self.next_boss_time = self.boss_first_time;
        self.spawn_opening_pair();
    }

    fn process(&mut self, delta: f64) {
        let run_state = autoload::run_state(&self.base());
        let (running, minutes, endless_minutes) = {
            let state = run_state.bind();
            (
                state.is_running(),
                state.elapsed_minutes(),
                state.endless_minutes(),
            )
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
        let endless = curves::endless_multiplier(endless_minutes);
        self.floor_timer += delta;
        self.debug_timer += delta;

        let (player_x, dead) = {
            let player = self.player.bind();
            (player.get_x(), player.is_dead())
        };
        if dead {
            return;
        }

        let car_count = self.manager.bind().count_tier(EnemyTier::MiniBoss);
        let boss_count = self.manager.bind().count_tier(EnemyTier::Boss);
        if self.previous_car_count > 0 && car_count == 0 {
            self.next_car_time = elapsed_seconds(minutes) + self.car_interval;
        }
        self.previous_car_count = car_count;

        let now = elapsed_seconds(minutes);
        let endless_mode = run_state.bind().is_endless();
        if endless_mode {
            if !self.recurring_bosses_started {
                self.next_boss_time = now.max(self.boss_recurring_start);
                self.recurring_bosses_started = true;
            }
            if now >= self.next_boss_time && self.spawn_boss(now, player_x, endless) {
                self.next_boss_time = now + self.boss_interval.max(0.1);
            }
        } else if boss_count == 0 && now >= self.next_boss_time {
            if self.spawn_boss(now, player_x, endless) {
                self.next_boss_time = f64::MAX;
            }
        }

        let boss_count = self.manager.bind().count_tier(EnemyTier::Boss);
        if car_count == 0 && boss_count == 0 && now >= self.next_car_time {
            self.spawn_car(now, player_x, endless);
        }

        let boss_active = boss_count > 0;
        let effective_rate = if boss_active { rate * 0.4 } else { rate };
        let budget_cap = (effective_rate * BUDGET_HORIZON_SECONDS).max(
            self.pending_spawn
                .as_ref()
                .map_or(0.0, |pending| pending.cost),
        );
        self.budget = (self.budget + effective_rate * delta).min(budget_cap);
        let active = self.manager.bind().get_active_count();
        if active < self.enemy_cap {
            self.spawn_budget_enemies(minutes, player_x, boss_active, endless);

            let active = self.manager.bind().get_active_count();
            let minimum = if boss_active {
                (curves::min_enemies(minutes) as f64 * 0.4) as i32
            } else {
                curves::min_enemies(minutes)
            };
            if active < minimum && self.floor_timer >= FLOOR_INTERVAL {
                if self.spawn_floor_enemy(minutes, player_x, boss_active, endless) {
                    self.floor_timer = 0.0;
                }
            }
        }

        if self.debug_timer >= 10.0 {
            self.debug_timer -= 10.0;
            let state = run_state.bind();
            godot_print!(
                "director: time={:.0}s active={} rate={:.2}/s hp={:.2} endless={:.2}x level={} honey={}",
                state.get_elapsed_time(),
                self.manager.bind().get_active_count(),
                rate,
                curves::hp_mult(minutes) * endless,
                endless,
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

        let Some(data) = self.floor_data(0.0, false) else {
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
            curves::speed_mult(0.0),
        );
        let right_spawned = self.manager.bind_mut().spawn(
            data,
            player_x + OPENING_DISTANCE,
            hp_multiplier,
            damage_multiplier,
            curves::speed_mult(0.0),
        );
        self.opening_spawned = left_spawned || right_spawned;
        self.next_side_left = true;
    }

    fn spawn_budget_enemies(
        &mut self,
        minutes: f64,
        player_x: f32,
        boss_active: bool,
        endless: f32,
    ) {
        let elapsed = minutes * 60.0;

        if elapsed < self.spawn_variety_time {
            self.pending_spawn = None;
            for _ in 0..MAX_SPAWNS_PER_FRAME {
                let Some((data, cost, pack_size)) = self.pick_candidate(elapsed, boss_active, true)
                else {
                    break;
                };
                if !self.spawn_pack(data, pack_size, minutes, player_x, elapsed, endless) {
                    break;
                }
                self.budget -= cost;
            }
            return;
        }

        for _ in 0..MAX_SPAWNS_PER_FRAME {
            if self.pending_spawn.is_none() {
                let Some((data, cost, pack_size)) = self.pick_candidate(elapsed, false, false)
                else {
                    break;
                };
                self.pending_spawn = Some(PendingSpawn {
                    data,
                    cost,
                    pack_size,
                });
            }

            let pending = self.pending_spawn.take().expect("pending spawn was set");
            if pending.cost > self.budget {
                self.pending_spawn = Some(pending);
                break;
            }

            if !self.spawn_pack(
                pending.data,
                pending.pack_size,
                minutes,
                player_x,
                elapsed,
                endless,
            ) {
                break;
            }
            self.budget -= pending.cost;
        }
    }

    fn spawn_pack(
        &mut self,
        data: Gd<EnemyData>,
        pack_size: i32,
        minutes: f64,
        player_x: f32,
        elapsed: f64,
        endless: f32,
    ) -> bool {
        let side = self.choose_side(elapsed, player_x);
        let origin = player_x + side * self.spawn_margin;
        let mut spawned_any = false;
        for index in 0..pack_size {
            let offset = (index as f32 - (pack_size - 1) as f32 * 0.5) * 16.0;
            let spawned = self.manager.bind_mut().spawn(
                data.clone(),
                origin + offset,
                curves::hp_mult(minutes) * endless,
                curves::damage_mult(minutes) * endless,
                curves::speed_mult(minutes),
            );
            spawned_any |= spawned;
        }
        if spawned_any && elapsed < 20.0 {
            self.next_side_left = !self.next_side_left;
        }
        spawned_any
    }

    fn spawn_floor_enemy(
        &mut self,
        minutes: f64,
        player_x: f32,
        boss_active: bool,
        endless: f32,
    ) -> bool {
        let elapsed = minutes * 60.0;
        let exclude_big_bear = elapsed < self.spawn_variety_time && boss_active;
        let Some(data) = self.floor_data(elapsed, exclude_big_bear) else {
            return false;
        };
        let side = self.choose_side(elapsed, player_x);
        let spawned = self.manager.bind_mut().spawn(
            data,
            player_x + side * self.spawn_margin,
            curves::hp_mult(minutes) * endless,
            curves::damage_mult(minutes) * endless,
            curves::speed_mult(minutes),
        );
        if spawned && elapsed < 20.0 {
            self.next_side_left = !self.next_side_left;
        }
        spawned
    }

    fn floor_data(&self, elapsed: f64, exclude_big_bear: bool) -> Option<Gd<EnemyData>> {
        self.roster
            .iter_shared()
            .filter(|data| {
                let values = data.bind();
                values.unlock_time <= elapsed
                    && (!exclude_big_bear || values.id != StringName::from("big_bear"))
            })
            .min_by(|a, b| a.bind().threat_cost.total_cmp(&b.bind().threat_cost))
    }

    fn pick_candidate(
        &self,
        elapsed: f64,
        boss_active: bool,
        budget_filtered: bool,
    ) -> Option<(Gd<EnemyData>, f64, i32)> {
        let mut candidates = Vec::new();
        let mut total_weight = 0.0;

        for data in self.roster.iter_shared() {
            let (cost, weight, pack_size) = {
                let values = data.bind();
                let cost = values.threat_cost.max(0.0) as f64;
                if values.unlock_time > elapsed
                    || cost <= 0.0
                    || (budget_filtered && boss_active && values.id == StringName::from("big_bear"))
                {
                    continue;
                }
                let pack_min = values.pack_min.max(1);
                let pack_max = values.pack_max.max(pack_min);
                let pack_size = if pack_min == pack_max {
                    pack_min
                } else {
                    godot::global::randi_range(pack_min as i64, pack_max as i64) as i32
                };
                let pack_cost = cost * pack_size as f64;
                if budget_filtered && pack_cost > self.budget {
                    continue;
                }
                let ramp = ((elapsed - values.unlock_time) / INTRO_RAMP_SECONDS).clamp(0.0, 1.0);
                (
                    pack_cost,
                    values.spawn_weight.max(0.0) as f64 * ramp,
                    pack_size,
                )
            };
            if weight <= 0.0 {
                continue;
            }

            total_weight += weight;
            candidates.push((data, cost, weight, pack_size));
        }

        if candidates.is_empty() || total_weight <= 0.0 {
            return None;
        }

        let mut roll = randf() as f64 * total_weight;
        for (data, cost, weight, pack_size) in candidates {
            roll -= weight;
            if roll <= 0.0 {
                return Some((data, cost, pack_size));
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

    fn spawn_car(&mut self, now: f64, player_x: f32, endless: f32) {
        let data = (*self.car_data).clone();
        let side = if randf() < 0.5 { -1.0 } else { 1.0 };
        let spawned = self.manager.bind_mut().spawn(
            data,
            player_x + side * 300.0,
            (1.0 + self.car_spawns as f32 * 0.6) * curves::late_hp_mult(now / 60.0) * endless,
            curves::damage_mult(now / 60.0) * endless,
            curves::speed_mult(now / 60.0),
        );
        if spawned {
            self.car_spawns += 1;
            self.next_car_time = f64::MAX;
            self.previous_car_count = 1;
        }
    }

    fn spawn_boss(&mut self, now: f64, player_x: f32, endless: f32) -> bool {
        let data = (*self.boss_data).clone();
        let facing = self.player.bind().get_facing() as f32;
        let spawned = self.manager.bind_mut().spawn(
            data,
            player_x - facing * 300.0,
            (1.0 + self.boss_spawns as f32 * 0.6) * curves::late_hp_mult(now / 60.0) * endless,
            curves::damage_mult(now / 60.0) * endless,
            curves::speed_mult(now / 60.0),
        );
        if spawned {
            self.boss_spawns += 1;
            autoload::events(&self.base())
                .signals()
                .boss_spawned()
                .emit();
        }
        spawned
    }
}

fn elapsed_seconds(minutes: f64) -> f64 {
    minutes * 60.0
}
