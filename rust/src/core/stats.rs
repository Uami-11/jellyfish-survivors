use std::collections::HashMap;

use godot::prelude::*;

use crate::data::passive_data::{PassiveData, PassiveStat};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub damage: f32,
    pub cooldown: f32,
    pub area: f32,
    pub speed: f32,
    pub extra_count: i32,
    pub magnet: f32,
    pub xp: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub revive: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            damage: 1.0,
            cooldown: 1.0,
            area: 1.0,
            speed: 1.0,
            extra_count: 0,
            magnet: 1.0,
            xp: 1.0,
            max_hp: 1.0,
            armor: 1.0,
            revive: 0.0,
        }
    }
}

impl Stats {
    pub const fn level_damage_multiplier(level: i32) -> f32 {
        let level = if level < 1 { 1 } else { level };
        1.0 + 0.075 * (level - 1) as f32
    }

    pub fn compute(
        owned: &HashMap<String, i32>,
        passives: &[Gd<PassiveData>],
        player_level: i32,
    ) -> Stats {
        let mut stats = Stats::default();
        let mut cooldown_bonus = 0.0;

        for passive in passives {
            let passive = passive.bind();
            let Some(level) = owned.get(&passive.id.to_string()).copied() else {
                continue;
            };
            let bonus = level.max(0) as f32 * passive.per_level;

            match passive.stat {
                PassiveStat::Damage => stats.damage += bonus,
                PassiveStat::Cooldown => cooldown_bonus += bonus,
                PassiveStat::Area => stats.area += bonus,
                PassiveStat::MoveSpeed => stats.speed += bonus,
                PassiveStat::Magnet => stats.magnet += bonus,
                PassiveStat::MaxHp => stats.max_hp += bonus,
                PassiveStat::XpGain => stats.xp += bonus,
            }
        }

        stats.damage *= Self::level_damage_multiplier(player_level);
        stats.cooldown = 1.0 / (1.0 + cooldown_bonus);

        stats
    }
}
