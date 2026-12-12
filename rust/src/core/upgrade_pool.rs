use std::collections::HashMap;

use godot::classes::{Node, Texture2D};
use godot::global::randi_range;
use godot::prelude::*;

use crate::core::autoload;
use crate::core::stats::Stats;
use crate::data::passive_data::PassiveData;
use crate::data::weapon_data::WeaponData;

/// A brand-new weapon is the most valuable card in the early game.
const NEW_WEAPON_WEIGHT: i32 = 100;
/// Leveling an owned weapon is still common, but less pushy than a new one.
const OWNED_WEAPON_WEIGHT: i32 = 60;
/// Number of picks during which rolls guarantee new weapons.
const INTRO_PICKS: i32 = 8;
/// Number of cards shown per level-up.
const CARDS_PER_ROLL: usize = 3;
/// How many of those cards must be unowned weapons during the intro.
const INTRO_WEAPON_CARDS: usize = 2;
/// Maximum number of distinct weapons/passives in a run loadout.
const MAX_WEAPONS: usize = 6;
const MAX_PASSIVES: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChoiceKind {
    NewWeapon,
    WeaponLevel,
    NewPassive,
    PassiveLevel,
}

/// One card. Built by `UpgradePool::roll`, consumed by the level-up screen.
#[derive(Clone)]
pub struct Choice {
    pub kind: ChoiceKind,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub icon: Option<Gd<Texture2D>>,
    pub is_new: bool,
}

#[derive(Clone, Default)]
struct RollSnapshot {
    owned_weapons: HashMap<String, i32>,
    owned_passives: HashMap<String, i32>,
    picks_taken: i32,
}

struct Candidate {
    choice: Choice,
    weight: i32,
    /// Unowned weapons are the only cards the intro rule may force.
    intro: bool,
}

/// Builds the three-card rolls from the authored weapon and passive resources.
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct UpgradePool {
    base: Base<Node>,

    #[export]
    #[init(val = Array::new())]
    weapons: Array<Gd<WeaponData>>,

    #[export]
    #[init(val = Array::new())]
    passives: Array<Gd<PassiveData>>,

    #[export]
    #[init(val = StringName::from("slash_crescent"))]
    starter_weapon_id: StringName,
}

#[godot_api]
impl UpgradePool {
    /// Roll three cards from the current run state.
    pub fn roll(&self) -> Vec<Choice> {
        let state = autoload::run_state(&self.base());
        let snapshot = {
            let state = state.bind();
            RollSnapshot {
                owned_weapons: state.owned_weapons().clone(),
                owned_passives: state.owned_passives().clone(),
                picks_taken: state.picks_taken(),
            }
        };
        self.roll_from_snapshot(&snapshot)
    }

    /// Apply a picked card. Deliberately emits no signals: callers finish the
    /// state change, drop every borrow, and only then emit.
    pub fn apply_choice(&mut self, choice: &Choice) {
        let passives: Vec<Gd<PassiveData>> = self.passives.iter_shared().collect();
        let mut state = autoload::run_state(&self.base());
        let mut state = state.bind_mut();
        match choice.kind {
            ChoiceKind::NewWeapon | ChoiceKind::WeaponLevel => {
                state.add_weapon_level(&choice.id);
            }
            ChoiceKind::NewPassive | ChoiceKind::PassiveLevel => {
                state.add_passive_level(&choice.id);
            }
        }
        state.register_pick();

        let stats = Stats::compute(state.owned_passives(), &passives, state.get_level());
        state.set_stats(stats);
    }

    pub fn starter_id(&self) -> String {
        self.starter_weapon_id.to_string()
    }

    pub fn find_weapon(&self, id: &str) -> Option<Gd<WeaponData>> {
        self.weapons
            .iter_shared()
            .find(|weapon| weapon.bind().id.to_string() == id)
    }

    pub fn first_weapon_id(&self) -> Option<String> {
        self.weapons
            .iter_shared()
            .next()
            .map(|weapon| weapon.bind().id.to_string())
    }
}

impl UpgradePool {
    /// Pure core: reads a snapshot, never mutates run state. `select_indices`
    /// below is the unit-tested part.
    fn roll_from_snapshot(&self, snapshot: &RollSnapshot) -> Vec<Choice> {
        let mut candidates = Vec::new();

        for weapon in self.weapons.iter_shared() {
            let candidate = weapon_candidate(&weapon, snapshot);
            if candidate.choice.is_new && snapshot.owned_weapons.len() >= MAX_WEAPONS {
                continue;
            }
            candidates.push(candidate);
        }
        for passive in self.passives.iter_shared() {
            let candidate = passive_candidate(&passive, snapshot);
            if candidate.choice.is_new && snapshot.owned_passives.len() >= MAX_PASSIVES {
                continue;
            }
            candidates.push(candidate);
        }

        if candidates.is_empty() {
            godot_error!("UpgradePool: no weapons or passives assigned; cannot roll");
            return Vec::new();
        }

        let weights: Vec<i32> = candidates
            .iter()
            .map(|candidate| candidate.weight)
            .collect();
        let intro: Vec<bool> = candidates.iter().map(|candidate| candidate.intro).collect();

        let mut rng = |max_exclusive: i32| {
            if max_exclusive <= 1 {
                0
            } else {
                randi_range(0, max_exclusive as i64 - 1) as i32
            }
        };

        let picked = select_indices(
            &weights,
            &intro,
            snapshot.picks_taken,
            CARDS_PER_ROLL,
            &mut rng,
        );

        picked
            .into_iter()
            .map(|index| candidates[index].choice.clone())
            .collect()
    }
}

fn weapon_candidate(weapon: &Gd<WeaponData>, snapshot: &RollSnapshot) -> Candidate {
    let data = weapon.bind();
    let id = data.id.to_string();
    let owned = snapshot.owned_weapons.get(&id).copied();
    let title = data.display_name.to_string();
    let icon = weapon_icon(&data);

    let (kind, subtitle, description, is_new, weight, intro) = match owned {
        Some(level) => (
            ChoiceKind::WeaponLevel,
            format!("Lv {level} → {}", level + 1),
            next_weapon_milestone(&data, level),
            false,
            OWNED_WEAPON_WEIGHT,
            false,
        ),
        None => (
            ChoiceKind::NewWeapon,
            "NEW".to_string(),
            description_or(&data.description, "New weapon"),
            true,
            NEW_WEAPON_WEIGHT,
            true,
        ),
    };

    Candidate {
        choice: Choice {
            kind,
            id,
            title,
            subtitle,
            description,
            icon,
            is_new,
        },
        weight,
        intro,
    }
}

fn passive_candidate(passive: &Gd<PassiveData>, snapshot: &RollSnapshot) -> Candidate {
    let data = passive.bind();
    let id = data.id.to_string();
    let owned = snapshot.owned_passives.get(&id).copied();
    let title = data.display_name.to_string();

    let (kind, subtitle, is_new) = match owned {
        Some(level) => (
            ChoiceKind::PassiveLevel,
            format!("Lv {level} → {}", level + 1),
            false,
        ),
        None => (ChoiceKind::NewPassive, "NEW".to_string(), true),
    };

    Candidate {
        choice: Choice {
            kind,
            id,
            title,
            subtitle,
            description: description_or(&data.description, "Passive upgrade"),
            icon: data.icon.clone(),
            is_new,
        },
        weight: data.weight.max(1),
        intro: false,
    }
}

/// Description for the next weapon level. A milestone that lands on the next
/// level is called out; otherwise the card advertises the normal damage growth.
fn next_weapon_milestone(data: &WeaponData, level: i32) -> String {
    let next = level + 1;
    let mut parts = Vec::new();

    if data.count_every > 0 && next / data.count_every > level / data.count_every {
        parts.push("+1 shot");
    }
    if data.pierce_every > 0 && next / data.pierce_every > level / data.pierce_every {
        parts.push("+1 pierce");
    }
    if data.area_every > 0 && next / data.area_every > level / data.area_every {
        parts.push("+15% area");
    }

    if parts.is_empty() {
        format!(
            "+{}% damage",
            (data.growth_per_level * 100.0).round() as i32
        )
    } else {
        parts.join(", ")
    }
}

fn weapon_icon(data: &WeaponData) -> Option<Gd<Texture2D>> {
    if let Some(icon) = data.icon.clone() {
        return Some(icon);
    }

    let frames = (*data.sprite_frames).clone();
    let icon_animation = if data.id == StringName::from("beam") {
        StringName::from("head")
    } else {
        data.anim.clone()
    };
    frames.get_frame_texture(&icon_animation, 0)
}

fn description_or(value: &GString, fallback: &str) -> String {
    let text = value.to_string();
    if text.trim().is_empty() {
        fallback.to_string()
    } else {
        text
    }
}

/// Weighted draw without replacement. The first `INTRO_PICKS` rolls reserve up
/// to two cards for unowned weapons, so the intro always introduces weapons.
fn select_indices(
    weights: &[i32],
    intro_flags: &[bool],
    picks_taken: i32,
    count: usize,
    rand: &mut impl FnMut(i32) -> i32,
) -> Vec<usize> {
    let total = weights.len().min(intro_flags.len());
    let mut available: Vec<usize> = (0..total).collect();
    let count = count.min(available.len());
    let mut picked = Vec::with_capacity(count);

    if picks_taken < INTRO_PICKS {
        let mut remaining_intro = INTRO_WEAPON_CARDS.min(count);
        while remaining_intro > 0 {
            let positions: Vec<usize> = available
                .iter()
                .enumerate()
                .filter(|&(_, &index)| intro_flags[index])
                .map(|(position, _)| position)
                .collect();
            if positions.is_empty() {
                break;
            }

            let position = positions[roll_index(rand, positions.len())];
            picked.push(available.remove(position));
            remaining_intro -= 1;
        }
    }

    while picked.len() < count && !available.is_empty() {
        let total_weight: i32 = available.iter().map(|&index| weights[index].max(1)).sum();
        let mut roll = roll_index(rand, total_weight.max(1) as usize) as i32;
        let mut chosen = available.len() - 1;

        for (position, &index) in available.iter().enumerate() {
            roll -= weights[index].max(1);
            if roll < 0 {
                chosen = position;
                break;
            }
        }

        picked.push(available.remove(chosen));
    }

    picked
}

fn roll_index(rand: &mut impl FnMut(i32) -> i32, exclusive_max: usize) -> usize {
    if exclusive_max <= 1 {
        return 0;
    }

    let value = rand(exclusive_max as i32);
    value.clamp(0, exclusive_max as i32 - 1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestRng(u32);

    impl TestRng {
        fn next(&mut self, max_exclusive: i32) -> i32 {
            if max_exclusive <= 1 {
                return 0;
            }
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((self.0 >> 8) % max_exclusive as u32) as i32
        }
    }

    #[test]
    fn intro_rule_forces_two_new_weapons() {
        let weights = [100, 100, 100, 100, 100, 40, 40, 40];
        let intro = [true, true, true, true, true, false, false, false];

        for seed in 1..200 {
            let mut rng = TestRng(seed);
            let picked = select_indices(&weights, &intro, 0, 3, &mut |max| rng.next(max));

            assert_eq!(picked.len(), 3);
            let intro_count = picked.iter().filter(|&&index| intro[index]).count();
            assert!(
                intro_count >= 2,
                "seed {seed} picked only {intro_count} intro cards: {picked:?}"
            );
        }
    }

    #[test]
    fn rolls_never_show_duplicates() {
        let weights = [100, 100, 100, 100, 100, 40, 40, 40];
        let intro = [true, true, true, true, true, false, false, false];

        for seed in 1..200 {
            let mut rng = TestRng(seed);
            let picked = select_indices(&weights, &intro, 8, 3, &mut |max| rng.next(max));

            let mut unique = picked.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), picked.len(), "seed {seed}: {picked:?}");
        }
    }

    #[test]
    fn intro_falls_back_when_few_new_weapons_exist() {
        let weights = [100, 40, 40];
        let intro = [true, false, false];
        let mut rng = TestRng(7);
        let picked = select_indices(&weights, &intro, 0, 3, &mut |max| rng.next(max));

        assert_eq!(picked.len(), 3);
    }
}
