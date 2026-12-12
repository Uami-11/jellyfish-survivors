use godot::classes::{Node2D, SpriteFrames};
use godot::prelude::*;

use crate::core::autoload;
use crate::core::stats::Stats;
use crate::data::weapon_data::{Aim, WeaponArchetype, WeaponData};
use crate::enemies::enemy_manager::{ENEMY_MANAGER_GROUP, EnemyManager, KnockbackMode};
use crate::weapons::effect::Effect;
use crate::weapons::projectile::Projectile;
use crate::world::player::Player;

/// How far behind the player a melee interval reaches, in pixels, so an enemy
/// overlapping the player exactly is still hit.
const MELEE_BEHIND: f32 = 4.0;

/// Safety floor so a zero `cooldown` in a `.tres` can't fire every frame.
const MIN_COOLDOWN: f64 = 0.01;

/// Group that lets projectiles find their parent layer without a hard-wired
/// path.
const PROJECTILE_LAYER_GROUP: &str = "projectile_layer";

/// Half-width of the screen used when picking random targets.
const VIEW_HALF_RANGE: f32 = 240.0;

const BEAM_ANIM_START: &str = "start";
const BEAM_ANIM_MIDDLE: &str = "middle";
const BEAM_ANIM_HEAD: &str = "head";

/// One weapon. All archetypes share this class; `WeaponData` selects the
/// behavior and the aim mode.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Weapon {
    base: Base<Node2D>,

    /// Set by `setup` before the weapon enters the tree.
    data: Option<Gd<WeaponData>>,

    /// Provided by the weapon holder, which owns the inspector-wired Player.
    player: Option<Gd<Player>>,

    #[init(val = 1)]
    level: i32,

    #[init(val = 0.0)]
    cooldown_timer: f64,

    manager: Option<Gd<EnemyManager>>,

    projectile_layer: Option<Gd<Node2D>>,

    #[init(val = 0)]
    volley_remaining: i32,

    #[init(val = 0)]
    volley_index: i32,

    #[init(val = 0.0)]
    volley_timer: f32,

    #[init(val = 0.0)]
    volley_gap: f32,

    volley_targets: Vec<f32>,

    delayed_hits: Vec<DelayedHit>,

    #[init(val = false)]
    manager_warning_printed: bool,

    #[init(val = false)]
    layer_warning_printed: bool,

    #[init(val = false)]
    aim_warning_printed: bool,
}

/// Snapshot of a `.tres` so helpers don't hold the resource borrow while
/// touching the manager or spawning nodes.
#[derive(Clone)]
struct WeaponSpec {
    display_name: GString,
    archetype: WeaponArchetype,
    aim: Aim,
    base_damage: f32,
    cooldown: f32,
    area: f32,
    knockback: f32,
    growth_per_level: f32,
    sprite_frames: Gd<SpriteFrames>,
    anim: StringName,
    anim_fps: f32,
    visual_scale: f32,
    count: i32,
    count_every: i32,
    pierce: i32,
    pierce_every: i32,
    area_every: i32,
    speed: f32,
    lifetime: f32,
    volley_gap: f32,
    hit_frame: i32,
    fire_sfx: StringName,
}

struct DelayedHit {
    timer: f32,
    x1: f32,
    x2: f32,
    damage: f32,
    knockback: KnockbackMode,
    knockback_amount: f32,
    shake_strength: f32,
    shake_duration: f32,
}

#[godot_api]
impl Weapon {
    #[func]
    pub fn get_level(&self) -> i32 {
        self.level
    }

    #[func]
    pub fn set_level(&mut self, level: i32) {
        self.level = level.max(1);
    }

    /// Called by the weapon holder before the node enters the tree. Children
    /// and the tree are not available here, so only plain state is assigned.
    pub fn setup(&mut self, data: Gd<WeaponData>, level: i32, player: Gd<Player>) {
        self.data = Some(data);
        self.player = Some(player);
        self.level = level.max(1);
        // Fire shortly after the level-up overlay closes instead of waiting a
        // full cooldown.
        self.cooldown_timer = 0.3;
    }

    pub fn get_weapon_id(&self) -> String {
        self.data
            .as_ref()
            .map(|data| data.bind().id.to_string())
            .unwrap_or_default()
    }
}

#[godot_api]
impl INode2D for Weapon {
    fn ready(&mut self) {
        // The manager and projectile layer may not have entered the tree yet
        // depending on tree order, so failed lookups are retried on the first
        // volley.
        self.resolve_manager();
        self.resolve_projectile_layer();
    }

    fn process(&mut self, delta: f64) {
        // Let hits that were already paid for land even if the player died in
        // the meantime.
        self.tick_delayed_hits(delta as f32);

        if self
            .player
            .as_ref()
            .map_or(true, |player| player.bind().is_dead())
        {
            return;
        }

        if self.volley_remaining > 0 {
            self.tick_volley(delta as f32);
            return;
        }

        self.cooldown_timer -= delta;
        if self.cooldown_timer > 0.0 {
            return;
        }

        self.cooldown_timer = 0.0;
        self.try_start_volley();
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

    fn resolve_projectile_layer(&mut self) -> bool {
        if self.projectile_layer.is_some() {
            return true;
        }

        let nodes = self
            .base()
            .get_tree()
            .get_nodes_in_group(PROJECTILE_LAYER_GROUP);
        for node in nodes.iter_shared() {
            if let Ok(layer) = node.clone().try_cast::<Node2D>() {
                self.projectile_layer = Some(layer);
                return true;
            }
        }

        false
    }

    fn read_spec(&self) -> Option<WeaponSpec> {
        let data = self.data.as_ref()?.bind();
        Some(WeaponSpec {
            display_name: data.display_name.clone(),
            archetype: data.archetype,
            aim: data.aim,
            base_damage: data.base_damage,
            cooldown: data.cooldown,
            area: data.area,
            knockback: data.knockback,
            growth_per_level: data.growth_per_level,
            sprite_frames: (*data.sprite_frames).clone(),
            anim: data.anim.clone(),
            anim_fps: data.anim_fps,
            visual_scale: data.visual_scale,
            count: data.count,
            count_every: data.count_every,
            pierce: data.pierce,
            pierce_every: data.pierce_every,
            area_every: data.area_every,
            speed: data.speed,
            lifetime: data.lifetime,
            volley_gap: data.volley_gap,
            hit_frame: data.hit_frame,
            fire_sfx: data.fire_sfx.clone(),
        })
    }

    fn player_pose(&self) -> Option<(f32, f32)> {
        self.player.as_ref().map(|player| {
            let player = player.bind();
            (player.get_x(), player.get_facing() as f32)
        })
    }

    fn milestone_steps(&self, every: i32) -> i32 {
        if every <= 0 {
            0
        } else {
            self.level.max(1) / every
        }
    }

    fn shot_count(&self, spec: &WeaponSpec, stats: &Stats) -> i32 {
        (spec.count + stats.extra_count + self.milestone_steps(spec.count_every)).max(1)
    }

    fn pierce_count(&self, spec: &WeaponSpec) -> i32 {
        spec.pierce + self.milestone_steps(spec.pierce_every)
    }

    fn area_multiplier(&self, spec: &WeaponSpec) -> f32 {
        1.0 + 0.15 * self.milestone_steps(spec.area_every) as f32
    }

    fn current_stats(&self) -> Stats {
        autoload::run_state(&self.base()).bind().stats()
    }

    fn supports_aim(archetype: WeaponArchetype, aim: Aim) -> bool {
        matches!(
            (archetype, aim),
            (WeaponArchetype::Melee, Aim::Facing)
                | (WeaponArchetype::Beam, Aim::Facing)
                | (WeaponArchetype::Pulse, Aim::SelfCentered)
                | (WeaponArchetype::Strike, Aim::RandomInView)
                | (
                    WeaponArchetype::Projectile,
                    Aim::Nearest | Aim::BothSides | Aim::Facing
                )
        )
    }

    fn try_start_volley(&mut self) {
        let Some(spec) = self.read_spec() else {
            return;
        };

        if !Self::supports_aim(spec.archetype, spec.aim) {
            if !self.aim_warning_printed {
                godot_warn!(
                    "Weapon {}: archetype {:?} does not support aim {:?}",
                    spec.display_name,
                    spec.archetype,
                    spec.aim
                );
                self.aim_warning_printed = true;
            }
            return;
        }

        if self.manager.is_none() && !self.resolve_manager() {
            if !self.manager_warning_printed {
                godot_error!(
                    "Weapon {}: no EnemyManager in group \"{ENEMY_MANAGER_GROUP}\"; \
                     the weapon will stay idle until one appears",
                    spec.display_name
                );
                self.manager_warning_printed = true;
            }
            return;
        }

        if spec.archetype == WeaponArchetype::Projectile && !self.resolve_projectile_layer() {
            if !self.layer_warning_printed {
                godot_error!(
                    "Weapon {}: no Node2D in group \"{PROJECTILE_LAYER_GROUP}\"; \
                     projectiles cannot spawn",
                    spec.display_name
                );
                self.layer_warning_printed = true;
            }
            return;
        }

        let stats = self.current_stats();
        let Some((player_x, _facing)) = self.player_pose() else {
            return;
        };
        let total = self.shot_count(&spec, &stats);

        let shots = match spec.aim {
            Aim::Nearest => {
                if self
                    .manager
                    .as_ref()
                    .and_then(|manager| manager.bind().nearest_x(player_x))
                    .is_none()
                {
                    // No target: leave the cooldown at zero and retry next frame.
                    return;
                }
                total
            }
            Aim::RandomInView => {
                let targets = self
                    .manager
                    .as_ref()
                    .map(|manager| {
                        manager
                            .bind()
                            .random_in_view(player_x, VIEW_HALF_RANGE, total)
                    })
                    .unwrap_or_default();
                if targets.is_empty() {
                    return;
                }
                self.volley_targets = targets;
                total.min(self.volley_targets.len() as i32)
            }
            _ => {
                self.volley_targets.clear();
                total
            }
        };

        self.volley_remaining = shots.max(1);
        self.volley_index = 0;
        self.volley_timer = 0.0;
        self.volley_gap = spec.volley_gap.max(0.0);
        self.cooldown_timer = ((spec.cooldown as f64) * (stats.cooldown as f64)).max(MIN_COOLDOWN);

        // Fire the first shot (or the whole volley when the gap is zero).
        self.tick_volley(0.0);
    }

    fn tick_volley(&mut self, delta: f32) {
        self.volley_timer -= delta;

        while self.volley_remaining > 0 && self.volley_timer <= 0.0 {
            self.fire_next_shot();
            self.volley_timer += self.volley_gap;
        }

        if self.volley_remaining <= 0 {
            self.volley_timer = 0.0;
            self.volley_targets.clear();
        }
    }

    fn fire_next_shot(&mut self) {
        let index = self.volley_index;
        let total_shots = self.volley_index + self.volley_remaining;
        self.volley_index += 1;
        self.volley_remaining -= 1;

        let Some(spec) = self.read_spec() else {
            return;
        };
        let stats = self.current_stats();
        let Some((player_x, facing)) = self.player_pose() else {
            return;
        };
        let damage = self.damage_for(&spec, &stats);

        if !spec.fire_sfx.is_empty() {
            autoload::events(&self.base())
                .signals()
                .sfx_requested()
                .emit(&spec.fire_sfx);
        }

        match spec.archetype {
            WeaponArchetype::Melee => {
                self.fire_melee(&spec, &stats, index, total_shots, player_x, facing, damage);
            }
            WeaponArchetype::Projectile => {
                self.fire_projectile(&spec, &stats, index, total_shots, player_x, facing, damage);
            }
            WeaponArchetype::Beam => {
                self.fire_beam(&spec, &stats, index, total_shots, player_x, facing, damage);
            }
            WeaponArchetype::Pulse => {
                self.fire_pulse(&spec, &stats, player_x, damage);
            }
            WeaponArchetype::Strike => {
                self.fire_strike(&spec, &stats, index, damage);
            }
        }
    }

    fn damage_for(&self, spec: &WeaponSpec, stats: &Stats) -> f32 {
        spec.base_damage * (1.0 + spec.growth_per_level * (self.level - 1) as f32) * stats.damage
    }

    fn hit_delay(spec: &WeaponSpec, anim: &StringName) -> f32 {
        let fps = if spec.anim_fps > 0.0 {
            spec.anim_fps
        } else {
            spec.sprite_frames.get_animation_speed(anim) as f32
        };

        spec.hit_frame.max(0) as f32 / fps.max(0.001)
    }

    fn natural_size(frames: &Gd<SpriteFrames>, anim: &StringName) -> Vector2 {
        let Some(texture) = frames.get_frame_texture(anim, 0) else {
            return Vector2::ZERO;
        };

        Vector2::new(texture.get_width() as f32, texture.get_height() as f32)
    }

    fn shot_direction(spec: &WeaponSpec, index: i32, facing: f32, total_shots: i32) -> f32 {
        match spec.aim {
            Aim::BothSides => {
                if index % 2 == 0 {
                    facing
                } else {
                    -facing
                }
            }
            Aim::Facing => {
                if matches!(
                    spec.archetype,
                    WeaponArchetype::Melee | WeaponArchetype::Beam
                ) && total_shots > 1
                    && index % 2 == 1
                {
                    -facing
                } else {
                    facing
                }
            }
            _ => facing,
        }
    }

    fn fire_melee(
        &mut self,
        spec: &WeaponSpec,
        stats: &Stats,
        index: i32,
        total_shots: i32,
        player_x: f32,
        facing: f32,
        damage: f32,
    ) {
        let dir = Self::shot_direction(spec, index, facing, total_shots);
        let reach = spec.area * stats.area * self.area_multiplier(spec);

        self.delayed_hits.push(DelayedHit {
            timer: Self::hit_delay(spec, &spec.anim),
            x1: player_x - dir * MELEE_BEHIND,
            x2: player_x + dir * reach,
            damage,
            knockback: KnockbackMode::Direction(dir),
            knockback_amount: spec.knockback,
            shake_strength: 0.0,
            shake_duration: 0.0,
        });

        let natural = Self::natural_size(&spec.sprite_frames, &spec.anim);
        let scale = Vector2::new(
            if natural.x > 0.0 {
                reach / natural.x
            } else {
                1.0
            },
            spec.visual_scale,
        );
        let world_x = player_x + dir * reach * 0.5;
        self.spawn_effect(spec, &spec.anim, world_x, scale, dir < 0.0, true);
    }

    fn fire_pulse(&mut self, spec: &WeaponSpec, stats: &Stats, player_x: f32, damage: f32) {
        let reach = spec.area * stats.area * self.area_multiplier(spec);

        self.delayed_hits.push(DelayedHit {
            timer: Self::hit_delay(spec, &spec.anim),
            x1: player_x - reach,
            x2: player_x + reach,
            damage,
            knockback: KnockbackMode::AwayFrom(player_x),
            knockback_amount: spec.knockback,
            shake_strength: 2.0,
            shake_duration: 0.15,
        });

        let natural = Self::natural_size(&spec.sprite_frames, &spec.anim);
        let diameter = 2.0 * reach;
        let fitted = if natural.x > 0.0 {
            diameter / natural.x
        } else {
            1.0
        };
        let scale = Vector2::splat(fitted * spec.visual_scale);
        self.spawn_effect(spec, &spec.anim, player_x, scale, false, true);
    }

    fn fire_strike(&mut self, spec: &WeaponSpec, stats: &Stats, index: i32, damage: f32) {
        let Some(target_x) = self.volley_targets.get(index as usize).copied() else {
            return;
        };

        let reach = spec.area * stats.area * self.area_multiplier(spec);

        self.delayed_hits.push(DelayedHit {
            timer: Self::hit_delay(spec, &spec.anim),
            x1: target_x - reach,
            x2: target_x + reach,
            damage,
            knockback: KnockbackMode::AwayFrom(target_x),
            knockback_amount: spec.knockback,
            shake_strength: 3.0,
            shake_duration: 0.2,
        });

        let natural = Self::natural_size(&spec.sprite_frames, &spec.anim);
        let diameter = 2.0 * reach;
        let fitted = if natural.x > 0.0 {
            diameter / natural.x
        } else {
            1.0
        };
        let scale = Vector2::splat(fitted * spec.visual_scale);
        self.spawn_effect(spec, &spec.anim, target_x, scale, false, false);
    }

    fn fire_beam(
        &mut self,
        spec: &WeaponSpec,
        stats: &Stats,
        index: i32,
        total_shots: i32,
        player_x: f32,
        facing: f32,
        damage: f32,
    ) {
        let dir = Self::shot_direction(spec, index, facing, total_shots);
        let reach = spec.area * stats.area * self.area_multiplier(spec);
        let middle_anim = StringName::from(BEAM_ANIM_MIDDLE);

        self.delayed_hits.push(DelayedHit {
            timer: Self::hit_delay(spec, &middle_anim),
            x1: player_x - dir * MELEE_BEHIND,
            x2: player_x + dir * reach,
            damage,
            knockback: KnockbackMode::Direction(dir),
            knockback_amount: spec.knockback,
            shake_strength: 0.0,
            shake_duration: 0.0,
        });

        self.spawn_beam_visual(spec, dir, reach, player_x);
    }

    fn fire_projectile(
        &mut self,
        spec: &WeaponSpec,
        stats: &Stats,
        index: i32,
        total_shots: i32,
        player_x: f32,
        facing: f32,
        damage: f32,
    ) {
        let dir = if spec.aim == Aim::Nearest {
            let Some(target_x) = self
                .manager
                .as_ref()
                .and_then(|manager| manager.bind().nearest_x(player_x))
            else {
                return;
            };
            let diff = target_x - player_x;
            if diff.abs() < 0.5 {
                facing
            } else {
                diff.signum()
            }
        } else {
            Self::shot_direction(spec, index, facing, total_shots)
        };

        self.spawn_projectile(spec, stats, dir, damage);
    }

    fn spawn_effect(
        &mut self,
        spec: &WeaponSpec,
        anim: &StringName,
        world_x: f32,
        scale: Vector2,
        flip_h: bool,
        follow_player: bool,
    ) {
        // Player-attached effects inherit movement through the weapon node.
        // World-space effects use the projectile layer so a strike explosion
        // stays where the target was.
        let parent = if follow_player {
            None
        } else {
            self.resolve_projectile_layer();
            self.projectile_layer.clone()
        };
        let parent_origin = match &parent {
            Some(layer) => layer.get_global_position(),
            None => self.base().get_global_position(),
        };
        let world_y = self
            .player
            .as_ref()
            .map(|player| player.get_global_position().y)
            .unwrap_or(0.0);
        let position = Vector2::new(
            (world_x - parent_origin.x).round(),
            (world_y - parent_origin.y).round(),
        );

        let mut effect = Effect::new_alloc();
        effect.bind_mut().setup(
            spec.sprite_frames.clone(),
            anim.clone(),
            spec.anim_fps,
            scale,
            position,
            flip_h,
        );
        if spec.archetype == WeaponArchetype::Pulse {
            effect.set_z_index(-1);
        }

        match parent {
            Some(mut layer) => layer.add_child(&effect),
            None => self.base_mut().add_child(&effect),
        }
    }

    fn spawn_projectile(&mut self, spec: &WeaponSpec, stats: &Stats, dir: f32, damage: f32) {
        let Some(mut layer) = self.projectile_layer.clone() else {
            return;
        };
        let Some(manager) = self.manager.clone() else {
            return;
        };

        let Some(player_position) = self
            .player
            .as_ref()
            .map(|player| player.get_global_position())
        else {
            return;
        };
        let speed = spec.speed * stats.speed;
        let pierce = self.pierce_count(spec);

        let mut projectile = Projectile::new_alloc();
        projectile.bind_mut().setup(
            manager,
            spec.sprite_frames.clone(),
            spec.anim.clone(),
            spec.anim_fps,
            spec.visual_scale,
            player_position,
            dir,
            speed,
            damage,
            pierce,
            spec.lifetime,
            spec.knockback,
        );
        layer.add_child(&projectile);
    }

    fn spawn_beam_visual(&mut self, spec: &WeaponSpec, dir: f32, reach: f32, player_x: f32) {
        let scale = spec.visual_scale.max(0.01);
        let start_anim = StringName::from(BEAM_ANIM_START);
        let middle_anim = StringName::from(BEAM_ANIM_MIDDLE);
        let head_anim = StringName::from(BEAM_ANIM_HEAD);

        let start_size = Self::natural_size(&spec.sprite_frames, &start_anim);
        let middle_size = Self::natural_size(&spec.sprite_frames, &middle_anim);
        let head_size = Self::natural_size(&spec.sprite_frames, &head_anim);

        let start_width = start_size.x.max(1.0) * scale;
        let head_width = head_size.x.max(1.0) * scale;

        self.spawn_effect(
            spec,
            &start_anim,
            player_x + dir * start_width * 0.5,
            Vector2::splat(scale),
            dir < 0.0,
            true,
        );
        self.spawn_effect(
            spec,
            &head_anim,
            player_x + dir * (reach - head_width * 0.5),
            Vector2::splat(scale),
            dir < 0.0,
            true,
        );

        let middle_length = reach - start_width - head_width;
        if middle_length > 0.5 {
            let middle_scale = Vector2::new(middle_length / middle_size.x.max(1.0), scale);
            self.spawn_effect(
                spec,
                &middle_anim,
                player_x + dir * (start_width + middle_length * 0.5),
                middle_scale,
                dir < 0.0,
                true,
            );
        }
    }

    fn tick_delayed_hits(&mut self, delta: f32) {
        if self.delayed_hits.is_empty() {
            return;
        }

        if self.manager.is_none() && !self.resolve_manager() {
            return;
        }

        let mut due = Vec::new();
        for (index, hit) in self.delayed_hits.iter_mut().enumerate() {
            hit.timer -= delta;
            if hit.timer <= 0.0 {
                due.push(index);
            }
        }

        if due.is_empty() {
            return;
        }

        let Some(mut manager) = self.manager.clone() else {
            return;
        };

        // Remove from the back so the remaining indices stay valid.
        for index in due.into_iter().rev() {
            let hit = self.delayed_hits.remove(index);
            if hit.shake_strength > 0.0 && hit.shake_duration > 0.0 {
                autoload::events(&self.base())
                    .signals()
                    .shake_requested()
                    .emit(hit.shake_strength, hit.shake_duration);
            }
            manager.bind_mut().damage_in_range(
                hit.x1,
                hit.x2,
                hit.damage,
                hit.knockback,
                hit.knockback_amount,
            );
        }
    }
}
