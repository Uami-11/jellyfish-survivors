use std::collections::HashMap;

use godot::prelude::*;

use super::curves;
use super::stats::Stats;
use crate::core::autoload;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct RunState {
    base: Base<Node>,

    #[init(val = 0.0)]
    elapsed_time: f64,
    #[init(val = 1)]
    level: i32,
    #[init(val = 0)]
    current_xp: i32,
    #[init(val = 3)]
    xp_to_next: i32,
    #[init(val = 0)]
    honey_total: i32,
    #[init(val = 0)]
    pending_level_ups: i32,
    #[init(val = 0)]
    kill_count: i32,

    owned_weapons: HashMap<String, i32>,

    owned_passives: HashMap<String, i32>,

    #[init(val = 0)]
    picks_taken: i32,

    upgrade_history: Vec<String>,

    #[init(val = Stats::default())]
    pub stats: Stats,

    #[init(val = true)]
    running: bool,

    #[init(val = false)]
    endless: bool,

    #[init(val = 0.0)]
    endless_started_at: f64,
}

#[godot_api]
impl RunState {
    #[func]
    pub fn reset(&mut self) {
        self.elapsed_time = 0.0;
        self.level = 1;
        self.current_xp = 0;
        self.xp_to_next = curves::xp_cost(1);
        self.honey_total = 0;
        self.pending_level_ups = 0;
        self.kill_count = 0;
        self.owned_weapons.clear();
        self.owned_passives.clear();
        self.picks_taken = 0;
        self.upgrade_history.clear();
        self.stats = Stats::default();
        self.running = true;
        self.endless = false;
        self.endless_started_at = 0.0;
    }

    #[func]
    pub fn tick(&mut self, delta: f64) {
        self.elapsed_time += delta;
    }

    #[func]
    pub fn register_kill(&mut self) {
        self.kill_count += 1;
    }

    #[func]
    pub fn get_elapsed_time(&self) -> f64 {
        self.elapsed_time
    }

    pub fn elapsed_minutes(&self) -> f64 {
        self.elapsed_time / 60.0
    }

    #[func]
    pub fn get_level(&self) -> i32 {
        self.level
    }

    #[func]
    pub fn get_current_xp(&self) -> i32 {
        self.current_xp
    }

    #[func]
    pub fn get_xp_to_next(&self) -> i32 {
        self.xp_to_next
    }

    #[func]
    pub fn get_honey_total(&self) -> i32 {
        self.honey_total
    }

    #[func]
    pub fn get_pending_level_ups(&self) -> i32 {
        self.pending_level_ups
    }

    #[func]
    pub fn get_kill_count(&self) -> i32 {
        self.kill_count
    }

    #[func]
    pub fn is_running(&self) -> bool {
        self.running
    }

    #[func]
    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }
}

impl RunState {
    pub fn start_endless(&mut self) {
        self.endless = true;
        self.endless_started_at = self.elapsed_time;
    }

    pub fn is_endless(&self) -> bool {
        self.endless
    }

    pub fn endless_minutes(&self) -> f64 {
        if self.endless {
            ((self.elapsed_time - self.endless_started_at) / 60.0).max(0.0)
        } else {
            0.0
        }
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    pub fn health_multiplier(&self) -> f32 {
        curves::health_multiplier(self.elapsed_time, self.endless_minutes())
    }

    pub fn set_stats(&mut self, stats: Stats) {
        self.stats = stats;
    }

    pub fn owned_weapons(&self) -> &HashMap<String, i32> {
        &self.owned_weapons
    }

    pub fn owned_passives(&self) -> &HashMap<String, i32> {
        &self.owned_passives
    }

    pub fn picks_taken(&self) -> i32 {
        self.picks_taken
    }

    pub fn upgrade_history(&self) -> &[String] {
        &self.upgrade_history
    }

    pub fn add_weapon_level(&mut self, id: &str) {
        *self.owned_weapons.entry(id.to_string()).or_insert(0) += 1;
        self.upgrade_history.push(id.to_string());
    }

    pub fn add_passive_level(&mut self, id: &str) {
        *self.owned_passives.entry(id.to_string()).or_insert(0) += 1;
        self.upgrade_history.push(id.to_string());
    }

    pub fn register_pick(&mut self) {
        self.picks_taken += 1;
    }

    pub fn add_xp(&mut self, amount: i32) {
        if !self.running || amount <= 0 {
            return;
        }
        self.current_xp += ((amount as f32) * self.stats.xp).round() as i32;
        while self.current_xp >= self.xp_to_next {
            self.current_xp -= self.xp_to_next;
            self.level += 1;
            self.pending_level_ups += 1;
            self.xp_to_next = curves::xp_cost(self.level);

            self.stats.damage = Stats::level_damage_multiplier(self.level)
                / Stats::level_damage_multiplier(self.level - 1)
                * self.stats.damage;
            autoload::events(&self.base())
                .signals()
                .level_up_pending()
                .emit();
        }
    }

    pub fn consume_level_up(&mut self) {
        self.pending_level_ups = (self.pending_level_ups - 1).max(0);
    }
}

#[godot_api]
impl INode for RunState {
    fn ready(&mut self) {
        let events = autoload::events(&self.base());
        events
            .signals()
            .honey_collected()
            .connect_other(self, Self::on_honey_collected);
        events
            .signals()
            .player_died()
            .connect_other(self, Self::on_player_died);
    }
}

impl RunState {
    fn on_honey_collected(&mut self, amount: i64) {
        self.honey_total += amount.max(0) as i32;
        self.add_xp(amount.max(0) as i32);
    }

    fn on_player_died(&mut self) {
        self.running = false;
    }
}
