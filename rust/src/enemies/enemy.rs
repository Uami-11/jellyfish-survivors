use godot::classes::{Node2D, Sprite2D};
use godot::prelude::*;

use crate::data::enemy_data::EnemyData;

/// How long the white hit flash lasts.
const HIT_FLASH_DURATION: f32 = 0.08;

/// Values above 1 brighten the sprite, so this reads as a flash.
const HIT_FLASH_COLOR: Color = Color::from_rgba(2.0, 2.0, 2.0, 1.0);

/// Time a knockback impulse takes to decay. The impulse is added on top of the
/// normal walk, so a hit reads as a shove rather than a teleport.
const KNOCKBACK_DURATION: f32 = 0.15;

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

    /// Float x is the source of truth; the node position is only a rounded view.
    #[init(val = 0.0)]
    x: f32,

    #[init(val = 0.0)]
    y_offset: f32,

    #[init(val = 1.0)]
    slow_multiplier: f32,

    #[init(val = false)]
    dead: bool,

    /// Locked on the first tick so walkers pass through instead of jittering
    /// around the player.
    #[init(val = 0.0)]
    move_dir: f32,

    #[init(val = 0.0)]
    knockback_remaining: f32,

    #[init(val = 0.0)]
    knockback_speed: f32,

    #[init(val = 0.0)]
    flash_timer: f32,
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
        self.y_offset = y_offset;
        self.slow_multiplier = 1.0;
        self.dead = false;
        self.move_dir = 0.0;
        self.knockback_remaining = 0.0;
        self.knockback_speed = 0.0;
        self.flash_timer = 0.0;
        self.sprite.set_modulate(Color::WHITE);

        self.data = Some(data);
        self.apply_transform();
    }

    #[func]
    pub fn tick(&mut self, delta: f64, player_x: f32, _player_facing: i32) {
        if self.dead {
            return;
        }

        if self.move_dir == 0.0 {
            self.move_dir = (player_x - self.x).signum();
            if self.move_dir == 0.0 {
                self.move_dir = 1.0;
            }
        }

        let delta = delta as f32;
        let speed = self.data.as_ref().map_or(0.0, |data| data.bind().speed);
        self.x += self.move_dir * speed * self.slow_multiplier * delta;
        self.tick_knockback(delta);
        self.tick_flash(delta);

        self.sprite.set_flip_h(player_x < self.x);
        self.apply_transform();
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
    pub fn get_contact_damage(&self) -> f32 {
        self.scaled_contact_damage
    }

    #[func]
    pub fn get_half_width(&self) -> f32 {
        self.data
            .as_ref()
            .map_or(0.0, |data| data.bind().half_width)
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

        let mut base = self.base_mut();
        base.set_position(Vector2::new(x, y));
        // Keep every enemy behind the player (z 0), while lower bears draw in front.
        base.set_z_index(y as i32 - 4);
    }
}
