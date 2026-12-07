use godot::classes::{Node2D, Sprite2D};
use godot::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum PickupKind {
    #[default]
    Honey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
enum PickupState {
    #[default]
    Idle,
    Attracted,
}

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Pickup {
    base: Base<Node2D>,

    #[export]
    sprite: OnEditor<Gd<Sprite2D>>,

    x: f32,
    value: i32,
    state: PickupState,
    attraction_time: f32,
    kind: PickupKind,
}

#[godot_api]
impl Pickup {
    pub fn setup(&mut self, x: f32, value: i32) {
        self.x = x;
        self.value = value.max(1);
        self.state = PickupState::Idle;
        self.attraction_time = 0.0;
        self.kind = PickupKind::Honey;
        self.refresh_visual();
        self.apply_position();
    }

    pub fn add_value(&mut self, value: i32) {
        self.value += value.max(0);
        self.refresh_visual();
    }

    pub fn is_idle(&self) -> bool {
        self.state == PickupState::Idle
    }
    pub fn get_x(&self) -> f32 {
        self.x
    }
    pub fn get_value(&self) -> i32 {
        self.value
    }
    pub fn attract(&mut self) {
        self.state = PickupState::Attracted;
    }

    pub fn tick_attracted(&mut self, delta: f32, player_x: f32) {
        if self.state != PickupState::Attracted {
            return;
        }
        self.attraction_time += delta;
        let direction = (player_x - self.x).signum();
        let speed = (80.0 + self.attraction_time * 520.0).min(460.0);
        self.x += direction * speed * delta;
        self.apply_position();
    }
}

impl Pickup {
    fn refresh_visual(&mut self) {
        let (scale, color) = if self.value >= 8 {
            (1.5, Color::from_rgb(1.0, 0.72, 0.1))
        } else if self.value >= 4 {
            (1.25, Color::from_rgb(1.0, 0.85, 0.2))
        } else {
            (1.0, Color::from_rgb(1.0, 0.95, 0.45))
        };
        self.sprite.set_scale(Vector2::splat(scale));
        self.sprite.set_modulate(color);
    }

    fn apply_position(&mut self) {
        let x = self.x.round();
        self.base_mut().set_position(Vector2::new(x, 8.0));
        self.base_mut().set_z_index(-5);
    }
}
