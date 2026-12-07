use godot::classes::{Node2D, Sprite2D};
use godot::prelude::*;

use crate::core::autoload;
use crate::core::stats::Stats;
use crate::data::weapon_data::{WeaponArchetype, WeaponData};
use crate::enemies::enemy_manager::{ENEMY_MANAGER_GROUP, EnemyManager};
use crate::world::player::Player;

/// How far behind the player a melee interval reaches, in pixels, so a bear
/// overlapping the player exactly is still hit.
const MELEE_BEHIND: f32 = 4.0;

/// How long the placeholder slash stays visible.
const SLASH_VISIBLE_TIME: f32 = 0.1;

/// Safety floor so a zero `cooldown` in a `.tres` can't fire every frame.
const MIN_COOLDOWN: f64 = 0.01;

/// One weapon. All archetypes share this class; `WeaponData.archetype` selects
/// the behavior. Step 3 only implements the melee swing.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Weapon {
    base: Base<Node2D>,

    #[export]
    data: OnEditor<Gd<WeaponData>>,

    /// Assigned in the Inspector. Runtime-spawned weapons can set this property
    /// through the generated setter.
    #[export]
    player: OnEditor<Gd<Player>>,

    #[export]
    slash_visual: OnEditor<Gd<Sprite2D>>,

    #[init(val = 1)]
    level: i32,

    #[init(val = 0.0)]
    cooldown_timer: f64,

    manager: Option<Gd<EnemyManager>>,

    #[init(val = 0.0)]
    slash_timer: f32,

    /// Pixel width of the slash texture, used to scale the visual to the reach.
    #[init(val = 0.0)]
    slash_base_width: f32,

    #[init(val = false)]
    manager_warning_printed: bool,
}

#[godot_api]
impl Weapon {
    #[func]
    pub fn get_level(&self) -> i32 {
        self.level
    }

    #[func]
    pub fn level_up(&mut self) {
        self.level += 1;
    }
}

#[godot_api]
impl INode2D for Weapon {
    fn ready(&mut self) {
        self.slash_visual.set_visible(false);
        self.slash_base_width = self
            .slash_visual
            .get_texture()
            .map_or(0.0, |texture| texture.get_width() as f32);

        // The manager may not have entered the tree yet depending on tree order,
        // so a failed lookup is retried on the first fire.
        self.resolve_manager();
    }

    fn process(&mut self, delta: f64) {
        // Keep the cosmetic timer running even if the player dies mid-swing.
        self.tick_slash_visual(delta);

        if self.player.bind().is_dead() {
            return;
        }

        self.cooldown_timer -= delta;
        if self.cooldown_timer > 0.0 {
            return;
        }

        if self.manager.is_none() && !self.resolve_manager() {
            if !self.manager_warning_printed {
                godot_error!(
                    "Weapon: no EnemyManager in group \"{ENEMY_MANAGER_GROUP}\"; \
                     the weapon will stay idle until one appears"
                );
                self.manager_warning_printed = true;
            }
            return;
        }

        // Read the stats at fire time so upgrades and Overdrive apply immediately.
        let stats = autoload::run_state(&self.base()).bind().stats();
        let cooldown = {
            let data = self.data.bind();
            (data.cooldown as f64) * (stats.cooldown as f64)
        };

        self.fire(stats);
        self.cooldown_timer += cooldown.max(MIN_COOLDOWN);
    }
}

impl Weapon {
    fn resolve_manager(&mut self) -> bool {
        if self.manager.is_some() {
            return true;
        }

        let nodes = self
            .base()
            .get_tree()
            .get_nodes_in_group(ENEMY_MANAGER_GROUP);
        for node in nodes.iter_shared() {
            if let Ok(manager) = node.clone().try_cast::<EnemyManager>() {
                self.manager = Some(manager);
                return true;
            }
        }

        false
    }

    fn tick_slash_visual(&mut self, delta: f64) {
        if self.slash_timer <= 0.0 {
            return;
        }

        self.slash_timer -= delta as f32;
        if self.slash_timer <= 0.0 {
            self.slash_timer = 0.0;
            self.slash_visual.set_visible(false);
        }
    }

    fn fire(&mut self, stats: Stats) {
        // Read the player into locals and let the borrow end before touching the
        // manager, whose kill path may eventually look at the player again.
        let (player_x, facing) = {
            let player = self.player.bind();
            (player.get_x(), player.get_facing() as f32)
        };

        let (archetype, base_damage, area, knockback, growth, display_name) = {
            let data = self.data.bind();
            (
                data.archetype,
                data.base_damage,
                data.area,
                data.knockback,
                data.growth_per_level,
                data.display_name.clone(),
            )
        };

        match archetype {
            WeaponArchetype::Melee => {
                let reach = area * stats.area;
                let damage = base_damage * (1.0 + growth * (self.level - 1) as f32) * stats.damage;

                // A tiny extension behind the player covers an exact overlap.
                let x1 = player_x - facing * MELEE_BEHIND;
                let x2 = player_x + facing * reach;

                if let Some(mut manager) = self.manager.clone() {
                    manager
                        .bind_mut()
                        .damage_in_range(x1, x2, damage, facing, knockback);
                }

                self.show_slash(facing, reach);
            }
            other => {
                godot_warn!("Weapon {display_name}: archetype {other:?} is not implemented yet");
            }
        }
    }

    fn show_slash(&mut self, facing: f32, reach: f32) {
        let center_x = (facing * reach * 0.5).round();

        let mut visual = self.slash_visual.clone();
        visual.set_position(Vector2::new(center_x, 0.0));
        visual.set_flip_h(facing < 0.0);

        if self.slash_base_width > 0.0 {
            visual.set_scale(Vector2::new(reach / self.slash_base_width, 1.0));
        }

        visual.set_visible(true);
        self.slash_timer = SLASH_VISIBLE_TIME;
    }
}
