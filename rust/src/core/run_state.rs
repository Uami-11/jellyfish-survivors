use godot::prelude::*;

use super::stats::Stats;
use crate::core::autoload;
use crate::core::stub_upgrades::StubUpgrade;

fn xp_curve(level: i32) -> i32 {
    let level_offset = level - 1;
    3 + 2 * level_offset + level_offset * level_offset
}

/// Per-run state. GameWorld owns the lifetime: reset() at run start, tick() every frame.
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
    gold_run: i32,
    #[init(val = 0)]
    pending_level_ups: i32,
    #[init(val = 0)]
    kill_count: i32,

    #[init(val = Stats::default())]
    pub stats: Stats,

    #[init(val = true)]
    running: bool,
}

#[godot_api]
impl RunState {
    #[func]
    pub fn reset(&mut self) {
        self.elapsed_time = 0.0;
        self.level = 1;
        self.current_xp = 0;
        self.xp_to_next = xp_curve(1);
        self.honey_total = 0;
        self.gold_run = 0;
        self.pending_level_ups = 0;
        self.kill_count = 0;
        self.stats = Stats::default();
        self.running = true;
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
    pub fn get_gold_run(&self) -> i32 {
        self.gold_run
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
    pub fn stats(&self) -> Stats {
        self.stats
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
            self.xp_to_next = xp_curve(self.level);
            autoload::events(&self.base())
                .signals()
                .level_up_pending()
                .emit();
        }
    }

    pub fn consume_level_up(&mut self) {
        self.pending_level_ups = (self.pending_level_ups - 1).max(0);
    }

    pub fn apply_stub_upgrade(&mut self, upgrade: StubUpgrade) {
        match upgrade {
            StubUpgrade::Damage => self.stats.damage *= 1.15,
            StubUpgrade::Cooldown => self.stats.cooldown *= 0.90,
            StubUpgrade::Area => self.stats.area *= 1.15,
            StubUpgrade::Magnet => self.stats.magnet *= 1.25,
            StubUpgrade::Xp => self.stats.xp *= 1.10,
        }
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
