use godot::classes::{AnimatedSprite2D, INode2D, Node2D, SpriteFrames};
use godot::prelude::*;

use crate::core::autoload;
use crate::data::enemy_data::{EnemyBehavior, EnemyData};

/// How long the white hit flash lasts.
const HIT_FLASH_DURATION: f32 = 0.08;

/// Values above 1 brighten the sprite, so this reads as a flash.
const HIT_FLASH_COLOR: Color = Color::from_rgba(2.0, 2.0, 2.0, 1.0);

/// Time a knockback impulse takes to decay. The impulse is added on top of the
/// normal walk, so a hit reads as a shove rather than a teleport.
const KNOCKBACK_DURATION: f32 = 0.15;

#[derive(Clone, Copy, Debug)]
pub struct AttackBox {
    pub x1: f32,
    pub x2: f32,
    pub damage: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum ChargerState {
    #[default]
    Enter,
    Rev,
    Dash,
    Brake,
    Turn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum BossState {
    #[default]
    Approach,
    Idle,
    BeamTelegraph,
    BeamFire,
}

/// One active bear. The manager owns it and calls `tick`; the enemy never calls
/// back into the manager.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Enemy {
    base: Base<Node2D>,

    #[export]
    sprite: OnEditor<Gd<AnimatedSprite2D>>,

    #[export]
    beam_start: OnEditor<Gd<AnimatedSprite2D>>,

    #[export]
    beam_middle: OnEditor<Gd<AnimatedSprite2D>>,

    #[export]
    beam_head: OnEditor<Gd<AnimatedSprite2D>>,

    #[export]
    #[init(val = 28.0)]
    health_bar_width: f32,

    #[export]
    #[init(val = 2.0)]
    health_bar_height: f32,

    #[export]
    #[init(val = -24.0)]
    health_bar_y: f32,

    data: Option<Gd<EnemyData>>,

    #[init(val = 0.0)]
    hp: f32,

    #[init(val = 0.0)]
    max_hp: f32,

    #[init(val = 0.0)]
    scaled_contact_damage: f32,

    #[init(val = 1.0)]
    damage_multiplier: f32,

    #[init(val = 1.0)]
    speed_multiplier: f32,

    /// Float x is the source of truth; the node position is only a rounded view.
    #[init(val = 0.0)]
    x: f32,

    #[init(val = 0.0)]
    y_offset: f32,

    #[init(val = 1.0)]
    slow_multiplier: f32,

    #[init(val = false)]
    dead: bool,

    /// Current movement direction. Walkers update this as the player passes
    /// them, while retaining it when they are exactly aligned with the player.
    #[init(val = 0.0)]
    move_dir: f32,

    #[init(val = 0.0)]
    knockback_remaining: f32,

    #[init(val = 0.0)]
    knockback_speed: f32,

    #[init(val = 0.0)]
    flash_timer: f32,

    charger_state: ChargerState,
    boss_state: BossState,
    state_timer: f32,
    attack_direction: f32,
    dash_speed: f32,
    dash_travelled: f32,
    beam_direction: f32,
}

#[godot_api]
impl Enemy {
    #[func]
    pub fn setup(
        &mut self,
        data: Gd<EnemyData>,
        x: f32,
        y_offset: f32,
        hp_multiplier: f32,
        damage_multiplier: f32,
        speed_multiplier: f32,
    ) {
        let (frames, anim, anim_fps, behavior) = {
            let data = data.bind();
            self.hp = data.max_hp * hp_multiplier.max(0.0);
            self.max_hp = self.hp;
            self.scaled_contact_damage = data.contact_damage * damage_multiplier.max(0.0);
            (
                (*data.sprite_frames).clone(),
                data.anim.clone(),
                data.anim_fps,
                data.behavior,
            )
        };

        self.sprite.set_sprite_frames(&frames);
        self.sprite.set_animation(&anim);
        let base_fps = frames.get_animation_speed(&anim) as f32;
        self.sprite.set_speed_scale(if anim_fps > 0.0 {
            anim_fps / base_fps.max(0.001)
        } else {
            1.0
        });
        self.sprite.play();

        self.x = x;
        self.damage_multiplier = damage_multiplier.max(0.0);
        self.speed_multiplier = speed_multiplier.max(0.0);
        self.y_offset = y_offset;
        self.slow_multiplier = 1.0;
        self.dead = false;
        self.move_dir = 0.0;
        self.knockback_remaining = 0.0;
        self.knockback_speed = 0.0;
        self.flash_timer = 0.0;
        self.charger_state = ChargerState::Enter;
        self.boss_state = BossState::Approach;
        self.state_timer = 0.0;
        self.attack_direction = 0.0;
        self.dash_speed = 0.0;
        self.dash_travelled = 0.0;
        self.beam_direction = 0.0;
        self.hide_beam();
        self.sprite.set_modulate(Color::WHITE);
        self.base_mut().queue_redraw();

        self.data = Some(data);
        if behavior == EnemyBehavior::BeamBoss {
            self.configure_beam();
        }
        self.apply_transform();
    }

    pub fn tick(
        &mut self,
        delta: f64,
        player_x: f32,
        _player_facing: i32,
        attacks: &mut Vec<AttackBox>,
    ) {
        if self.dead {
            return;
        }

        let delta = delta as f32;
        let behavior = self
            .data
            .as_ref()
            .map_or(EnemyBehavior::Walker, |data| data.bind().behavior);
        match behavior {
            EnemyBehavior::Walker => self.tick_walker(delta, player_x),
            EnemyBehavior::Charger => self.tick_charger(delta, player_x, attacks),
            EnemyBehavior::BeamBoss => self.tick_boss(delta, player_x, attacks),
        }

        self.tick_knockback(delta);
        self.tick_flash(delta);
        self.apply_transform();
    }

    fn tick_walker(&mut self, delta: f32, player_x: f32) {
        let direction_to_player = (player_x - self.x).signum();
        if direction_to_player != 0.0 {
            self.move_dir = direction_to_player;
        } else if self.move_dir == 0.0 {
            self.move_dir = 1.0;
        }

        let speed =
            self.data.as_ref().map_or(0.0, |data| data.bind().speed) * self.speed_multiplier;
        self.x += self.move_dir * speed * self.slow_multiplier * delta;
        self.set_sprite_flip(player_x < self.x);
    }

    fn tick_charger(&mut self, delta: f32, player_x: f32, attacks: &mut Vec<AttackBox>) {
        let values = self.data.as_ref().unwrap().bind();
        let half_width = values.half_width;
        let enter_speed = values.enter_speed;
        let stage_distance = values.stage_distance;
        let rev_time = values.rev_time;
        let dash_speed = values.dash_speed;
        let dash_distance = values.dash_distance;
        let dash_damage = values.dash_damage;
        let turn_pause = values.turn_pause;
        drop(values);

        match self.charger_state {
            ChargerState::Enter => {
                let direction = (player_x - self.x).signum();
                self.x += direction * enter_speed * self.speed_multiplier * delta;
                self.set_sprite_flip(direction < 0.0);
                if (player_x - self.x).abs() <= stage_distance {
                    self.charger_state = ChargerState::Rev;
                    self.state_timer = rev_time;
                    self.attack_direction = (player_x - self.x).signum();
                    if self.attack_direction == 0.0 {
                        self.attack_direction = 1.0;
                    }
                    self.sprite
                        .set_modulate(Color::from_rgba(1.0, 0.35, 0.35, 1.0));
                }
            }
            ChargerState::Rev => {
                self.set_sprite_flip(self.attack_direction < 0.0);
                self.state_timer -= delta;
                let pulse = 0.35 + (self.state_timer * 18.0).sin().abs() * 0.65;
                self.sprite
                    .set_modulate(Color::from_rgba(1.0, pulse, pulse, 1.0));
                if self.state_timer <= 0.0 {
                    self.charger_state = ChargerState::Dash;
                    self.dash_speed = 0.0;
                    self.dash_travelled = 0.0;
                    self.sprite.set_modulate(Color::WHITE);
                }
            }
            ChargerState::Dash => {
                self.set_sprite_flip(self.attack_direction < 0.0);
                let scaled_dash_speed = dash_speed * self.speed_multiplier;
                self.dash_speed =
                    (self.dash_speed + scaled_dash_speed * 3.0 * delta).min(scaled_dash_speed);
                let movement = self.dash_speed * delta;
                let old_x = self.x;
                self.x += self.attack_direction * movement;
                self.dash_travelled += movement;
                attacks.push(AttackBox {
                    x1: self.x - half_width,
                    x2: self.x + half_width,
                    damage: dash_damage,
                });
                if self.dash_travelled >= dash_distance {
                    self.charger_state = ChargerState::Brake;
                }
                if old_x == self.x {
                    self.charger_state = ChargerState::Brake;
                }
            }
            ChargerState::Brake => {
                self.set_sprite_flip(self.attack_direction < 0.0);
                self.x += self.attack_direction * self.dash_speed * delta;
                self.dash_speed *= (-8.0 * delta).exp();
                if self.dash_speed < 5.0 {
                    self.charger_state = ChargerState::Turn;
                    self.state_timer = turn_pause;
                }
            }
            ChargerState::Turn => {
                self.state_timer -= delta;
                if self.state_timer <= 0.0 {
                    self.charger_state = ChargerState::Enter;
                    self.sprite.set_modulate(Color::WHITE);
                }
            }
        }
    }

    fn tick_boss(&mut self, delta: f32, player_x: f32, attacks: &mut Vec<AttackBox>) {
        let values = self.data.as_ref().unwrap().bind();
        let speed = values.speed * self.speed_multiplier;
        let preferred_range = values.preferred_range;
        let attack_gap = values.attack_gap;
        let beam_reach = values.beam_reach;
        let beam_telegraph = values.beam_telegraph;
        let beam_duration = values.beam_duration;
        let beam_damage = values.beam_damage;
        drop(values);

        match self.boss_state {
            BossState::Approach => {
                let distance = player_x - self.x;
                if distance.abs() > preferred_range {
                    self.x += distance.signum() * speed * delta;
                } else {
                    self.boss_state = BossState::Idle;
                    self.state_timer = attack_gap;
                }
                self.set_sprite_flip(distance < 0.0);
            }
            BossState::Idle => {
                self.state_timer -= delta;
                if self.state_timer <= 0.0 && (player_x - self.x).abs() <= 220.0 {
                    self.beam_direction = (player_x - self.x).signum();
                    if self.beam_direction == 0.0 {
                        self.beam_direction = 1.0;
                    }
                    self.boss_state = BossState::BeamTelegraph;
                    self.state_timer = beam_telegraph;
                    self.sprite
                        .set_modulate(Color::from_rgba(1.0, 0.35, 0.35, 1.0));
                    self.show_beam(beam_reach, false);
                    autoload::events(&self.base())
                        .signals()
                        .sfx_requested()
                        .emit(&StringName::from("boss_beam"));
                }
            }
            BossState::BeamTelegraph => {
                self.state_timer -= delta;
                self.show_beam(beam_reach, true);
                if self.state_timer <= 0.0 {
                    self.boss_state = BossState::BeamFire;
                    self.state_timer = beam_duration;
                }
            }
            BossState::BeamFire => {
                self.state_timer -= delta;
                self.show_beam(beam_reach, false);
                let end = self.x + self.beam_direction * beam_reach;
                attacks.push(AttackBox {
                    x1: self.x.min(end),
                    x2: self.x.max(end),
                    damage: beam_damage,
                });
                if self.state_timer <= 0.0 {
                    self.finish_boss_attack(attack_gap);
                }
            }
        }
    }

    fn finish_boss_attack(&mut self, attack_gap: f32) {
        self.boss_state = BossState::Idle;
        self.state_timer = attack_gap;
        self.sprite.set_modulate(Color::WHITE);
        self.hide_beam();
    }

    /// Returns `true` when this hit killed the enemy. The manager removes it.
    #[func]
    pub fn take_damage(&mut self, amount: f32) -> bool {
        if self.dead {
            return false;
        }

        self.hp = (self.hp - amount).max(0.0);
        self.base_mut().queue_redraw();
        self.flash_timer = HIT_FLASH_DURATION;
        self.sprite.set_modulate(HIT_FLASH_COLOR);

        if self.hp <= 0.0 {
            self.dead = true;
            true
        } else {
            false
        }
    }

    /// Push the enemy `amount` pixels away from `dir` over a short decay. The
    /// manager applies this on top of the normal walk.
    #[func]
    pub fn apply_knockback(&mut self, dir: f32, amount: f32) {
        if self.dead || amount <= 0.0 {
            return;
        }

        let behavior = self
            .data
            .as_ref()
            .map_or(EnemyBehavior::Walker, |data| data.bind().behavior);
        if behavior == EnemyBehavior::Charger
            && matches!(
                self.charger_state,
                ChargerState::Rev | ChargerState::Dash | ChargerState::Brake
            )
        {
            return;
        }
        let resist = self
            .data
            .as_ref()
            .map_or(0.0, |data| data.bind().knockback_resist.clamp(0.0, 1.0));
        let amount = amount * (1.0 - resist);
        if amount <= 0.0 {
            return;
        }
        let dir = if dir >= 0.0 { 1.0 } else { -1.0 };
        self.knockback_remaining = KNOCKBACK_DURATION;
        // Linear decay from v0 to 0 over KNOCKBACK_DURATION moves exactly `amount`.
        self.knockback_speed = dir * 2.0 * amount / KNOCKBACK_DURATION;
    }

    #[func]
    pub fn get_x(&self) -> f32 {
        self.x
    }

    #[func]
    pub fn is_dead(&self) -> bool {
        self.dead
    }

    #[func]
    pub fn get_data_id(&self) -> StringName {
        self.data
            .as_ref()
            .map(|data| data.bind().id.clone())
            .unwrap_or_default()
    }

    pub fn get_data(&self) -> Option<Gd<EnemyData>> {
        self.data.clone()
    }

    #[func]
    pub fn current_contact_damage(&self) -> f32 {
        let behavior = self
            .data
            .as_ref()
            .map_or(EnemyBehavior::Walker, |data| data.bind().behavior);
        if behavior == EnemyBehavior::Charger && self.charger_state == ChargerState::Dash {
            self.data
                .as_ref()
                .map_or(self.scaled_contact_damage, |data| {
                    data.bind().dash_damage * self.damage_multiplier
                })
        } else {
            self.scaled_contact_damage
        }
    }

    #[func]
    pub fn get_half_width(&self) -> f32 {
        self.data
            .as_ref()
            .map_or(0.0, |data| data.bind().half_width)
    }

    pub fn get_tier(&self) -> crate::data::enemy_data::EnemyTier {
        self.data
            .as_ref()
            .map_or(Default::default(), |data| data.bind().tier)
    }
}

#[godot_api]
impl INode2D for Enemy {
    fn draw(&mut self) {
        let width = self.health_bar_width.max(1.0);
        let height = self.health_bar_height.max(1.0);
        let ratio = (self.hp / self.max_hp.max(0.001)).clamp(0.0, 1.0);
        let x = -width * 0.5;
        let y = self.health_bar_y;

        self.base_mut().draw_rect(
            Rect2::new(Vector2::new(x, y), Vector2::new(width, height)),
            Color::from_rgba(0.08, 0.02, 0.02, 0.95),
        );
        if ratio > 0.0 {
            self.base_mut().draw_rect(
                Rect2::new(Vector2::new(x, y), Vector2::new(width * ratio, height)),
                Color::from_rgba(0.9, 0.08, 0.08, 1.0),
            );
        }
    }
}

impl Enemy {
    fn configure_beam(&mut self) {
        let data = self.data.as_ref().unwrap().bind();
        let frames = (*data.beam_sprite_frames).clone();
        let fps = data.beam_anim_fps;
        let start_anim = data.beam_start_anim.clone();
        let middle_anim = data.beam_middle_anim.clone();
        let head_anim = data.beam_head_anim.clone();
        drop(data);

        Self::configure_beam_sprite(&mut self.beam_start, &frames, &start_anim, fps);
        Self::configure_beam_sprite(&mut self.beam_middle, &frames, &middle_anim, fps);
        Self::configure_beam_sprite(&mut self.beam_head, &frames, &head_anim, fps);
    }

    fn configure_beam_sprite(
        sprite: &mut OnEditor<Gd<AnimatedSprite2D>>,
        frames: &Gd<SpriteFrames>,
        animation: &StringName,
        fps: f32,
    ) {
        sprite.set_sprite_frames(frames);
        sprite.set_animation(animation);
        let base_fps = frames.get_animation_speed(animation) as f32;
        sprite.set_speed_scale(if fps > 0.0 {
            fps / base_fps.max(0.001)
        } else {
            1.0
        });
        sprite.play();
        sprite.set_visible(false);
    }

    fn show_beam(&mut self, reach: f32, pulsing: bool) {
        let data = self.data.as_ref().unwrap().bind();
        let frames = (*data.beam_sprite_frames).clone();
        let start_anim = data.beam_start_anim.clone();
        let middle_anim = data.beam_middle_anim.clone();
        let head_anim = data.beam_head_anim.clone();
        let scale = data.beam_scale.max(0.01);
        drop(data);

        let start_size = Self::beam_size(&frames, &start_anim);
        let middle_size = Self::beam_size(&frames, &middle_anim);
        let head_size = Self::beam_size(&frames, &head_anim);
        let start_width = start_size.x.max(1.0) * scale;
        let head_width = head_size.x.max(1.0) * scale;
        let middle_length = (reach - start_width - head_width).max(0.0);
        let direction = self.beam_direction;
        let flip = direction < 0.0;

        self.beam_start.set_visible(true);
        self.beam_start
            .set_position(Vector2::new(direction * start_width * 0.5, 0.0));
        self.beam_start.set_scale(Vector2::splat(scale));
        self.beam_start.set_flip_h(flip);

        self.beam_head.set_visible(true);
        self.beam_head
            .set_position(Vector2::new(direction * (reach - head_width * 0.5), 0.0));
        self.beam_head.set_scale(Vector2::splat(scale));
        self.beam_head.set_flip_h(flip);

        self.beam_middle.set_visible(middle_length > 0.5);
        self.beam_middle.set_position(Vector2::new(
            direction * (start_width + middle_length * 0.5),
            0.0,
        ));
        self.beam_middle
            .set_scale(Vector2::new(middle_length / middle_size.x.max(1.0), scale));
        self.beam_middle.set_flip_h(flip);

        let color = if pulsing {
            let pulse = 0.45 + (self.state_timer * 16.0).sin().abs() * 0.55;
            Color::from_rgba(1.0, pulse, pulse, 0.85)
        } else {
            Color::WHITE
        };
        self.beam_start.set_modulate(color);
        self.beam_middle.set_modulate(color);
        self.beam_head.set_modulate(color);
    }

    fn hide_beam(&mut self) {
        self.beam_start.set_visible(false);
        self.beam_middle.set_visible(false);
        self.beam_head.set_visible(false);
        self.beam_start.set_modulate(Color::WHITE);
        self.beam_middle.set_modulate(Color::WHITE);
        self.beam_head.set_modulate(Color::WHITE);
    }

    fn beam_size(frames: &Gd<SpriteFrames>, animation: &StringName) -> Vector2 {
        frames
            .get_frame_texture(animation, 0)
            .map(|texture| texture.get_size())
            .unwrap_or(Vector2::ONE)
    }

    fn set_sprite_flip(&mut self, desired_flip: bool) {
        // The imported enemy artwork faces opposite the movement convention.
        self.sprite.set_flip_h(!desired_flip);
    }

    fn tick_knockback(&mut self, delta: f32) {
        if self.knockback_remaining <= 0.0 {
            return;
        }

        let step = delta.min(self.knockback_remaining);
        let factor = self.knockback_remaining / KNOCKBACK_DURATION;
        self.x += self.knockback_speed * factor * step;
        self.knockback_remaining -= step;

        if self.knockback_remaining <= 0.0 {
            self.knockback_remaining = 0.0;
            self.knockback_speed = 0.0;
        }
    }

    fn tick_flash(&mut self, delta: f32) {
        if self.flash_timer <= 0.0 {
            return;
        }

        self.flash_timer -= delta;
        if self.flash_timer <= 0.0 {
            self.flash_timer = 0.0;
            self.sprite.set_modulate(Color::WHITE);
        }
    }

    fn apply_transform(&mut self) {
        let x = self.x.round();
        let y = self.y_offset.round();
        let z_offset = self.data.as_ref().map_or(0, |data| {
            if data.bind().id == StringName::from("big_bear") {
                1
            } else {
                0
            }
        });

        let mut base = self.base_mut();
        base.set_position(Vector2::new(x, y));
        // Keep every enemy behind the player (z 0), while lower bears draw in front.
        base.set_z_index(y as i32 - 4 + z_offset);
    }
}
