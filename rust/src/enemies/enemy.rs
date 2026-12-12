use godot::classes::{Node2D, Sprite2D};
use godot::prelude::*;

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
    SweepTelegraph,
    SweepFire,
    ColumnTelegraph,
    ColumnFire,
}

/// One active bear. The manager owns it and calls `tick`; the enemy never calls
/// back into the manager.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Enemy {
    base: Base<Node2D>,

    #[export]
    sprite: OnEditor<Gd<Sprite2D>>,

    data: Option<Gd<EnemyData>>,

    #[init(val = 0.0)]
    hp: f32,

    #[init(val = 0.0)]
    scaled_contact_damage: f32,

    #[init(val = 1.0)]
    damage_multiplier: f32,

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
    next_boss_attack_sweep: bool,
    boss_columns: Vec<f32>,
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
    ) {
        {
            let data = data.bind();
            self.hp = data.max_hp * hp_multiplier.max(0.0);
            self.scaled_contact_damage = data.contact_damage * damage_multiplier.max(0.0);

            if let Some(texture) = data.texture.as_ref() {
                self.sprite.set_texture(texture);
            }
        }

        self.x = x;
        self.damage_multiplier = damage_multiplier.max(0.0);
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
        self.next_boss_attack_sweep = true;
        self.boss_columns.clear();
        self.sprite.set_modulate(Color::WHITE);

        self.data = Some(data);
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

        let speed = self.data.as_ref().map_or(0.0, |data| data.bind().speed);
        self.x += self.move_dir * speed * self.slow_multiplier * delta;
        self.sprite.set_flip_h(player_x < self.x);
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
                self.x += direction * enter_speed * delta;
                self.sprite.set_flip_h(direction < 0.0);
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
                self.sprite.set_flip_h(self.attack_direction < 0.0);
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
                self.sprite.set_flip_h(self.attack_direction < 0.0);
                self.dash_speed = (self.dash_speed + dash_speed * 3.0 * delta).min(dash_speed);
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
                self.sprite.set_flip_h(self.attack_direction < 0.0);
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
        let speed = values.speed;
        let preferred_range = values.preferred_range;
        let attack_gap = values.attack_gap;
        let sweep_reach = values.sweep_reach;
        let sweep_telegraph = values.sweep_telegraph;
        let sweep_damage = values.sweep_damage;
        let column_count = values.column_count.max(1);
        let column_spacing = values.column_spacing;
        let column_width = values.column_width;
        let column_telegraph = values.column_telegraph;
        let column_damage = values.column_damage;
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
                self.sprite.set_flip_h(distance < 0.0);
            }
            BossState::Idle => {
                self.state_timer -= delta;
                if self.state_timer <= 0.0 && (player_x - self.x).abs() <= 220.0 {
                    if self.next_boss_attack_sweep {
                        self.attack_direction = (player_x - self.x).signum();
                        if self.attack_direction == 0.0 {
                            self.attack_direction = 1.0;
                        }
                        self.boss_state = BossState::SweepTelegraph;
                        self.state_timer = sweep_telegraph;
                    } else {
                        self.boss_columns.clear();
                        self.boss_columns.push(player_x);
                        for index in 1..column_count {
                            let side = if index % 2 == 0 { 1.0 } else { -1.0 };
                            self.boss_columns
                                .push(player_x + side * column_spacing * index as f32);
                        }
                        self.boss_state = BossState::ColumnTelegraph;
                        self.state_timer = column_telegraph;
                    }
                    self.sprite
                        .set_modulate(Color::from_rgba(1.0, 0.35, 0.35, 1.0));
                }
            }
            BossState::SweepTelegraph => {
                self.state_timer -= delta;
                if self.state_timer <= 0.0 {
                    self.boss_state = BossState::SweepFire;
                    self.state_timer = 0.4;
                }
            }
            BossState::SweepFire => {
                self.state_timer -= delta;
                let end = self.x + self.attack_direction * sweep_reach;
                attacks.push(AttackBox {
                    x1: self.x.min(end),
                    x2: self.x.max(end),
                    damage: sweep_damage,
                });
                if self.state_timer <= 0.0 {
                    self.finish_boss_attack(attack_gap);
                }
            }
            BossState::ColumnTelegraph => {
                self.state_timer -= delta;
                if self.state_timer <= 0.0 {
                    self.boss_state = BossState::ColumnFire;
                    self.state_timer = 0.3;
                }
            }
            BossState::ColumnFire => {
                self.state_timer -= delta;
                for &column in &self.boss_columns {
                    attacks.push(AttackBox {
                        x1: column - column_width * 0.5,
                        x2: column + column_width * 0.5,
                        damage: column_damage,
                    });
                }
                if self.state_timer <= 0.0 {
                    self.finish_boss_attack(attack_gap);
                }
            }
        }
    }

    fn finish_boss_attack(&mut self, attack_gap: f32) {
        self.next_boss_attack_sweep = !self.next_boss_attack_sweep;
        self.boss_state = BossState::Idle;
        self.state_timer = attack_gap;
        self.sprite.set_modulate(Color::WHITE);
    }

    /// Returns `true` when this hit killed the enemy. The manager removes it.
    #[func]
    pub fn take_damage(&mut self, amount: f32) -> bool {
        if self.dead {
            return false;
        }

        self.hp = (self.hp - amount).max(0.0);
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

impl Enemy {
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
