use godot::classes::{Node2D, Sprite2D};
use godot::prelude::*;

use crate::data::enemy_data::EnemyData;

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
}

#[godot_api]
impl Enemy {
    #[func]
    pub fn setup(&mut self, data: Gd<EnemyData>, x: f32, y_offset: f32) {
        {
            let data = data.bind();
            self.hp = data.max_hp;

            if let Some(texture) = data.texture.as_ref() {
                self.sprite.set_texture(texture);
            }
        }

        self.x = x;
        self.y_offset = y_offset;
        self.slow_multiplier = 1.0;
        self.dead = false;
        self.move_dir = 0.0;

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

        let speed = self.data.as_ref().map_or(0.0, |data| data.bind().speed);
        self.x += self.move_dir * speed * self.slow_multiplier * delta as f32;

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
        if self.hp <= 0.0 {
            self.dead = true;
            true
        } else {
            false
        }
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

    #[func]
    pub fn get_contact_damage(&self) -> f32 {
        self.data
            .as_ref()
            .map_or(0.0, |data| data.bind().contact_damage)
    }

    #[func]
    pub fn get_half_width(&self) -> f32 {
        self.data
            .as_ref()
            .map_or(0.0, |data| data.bind().half_width)
    }
}

impl Enemy {
    fn apply_transform(&mut self) {
        let x = self.x.round();
        let y = self.y_offset.round();

        let mut base = self.base_mut();
        base.set_position(Vector2::new(x, y));
        // Keep every enemy behind the player (z 0), while lower bears draw in front.
        base.set_z_index(y as i32 - 4);
    }
}
