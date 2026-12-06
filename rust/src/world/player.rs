use godot::classes::{Input, Node2D, Sprite2D};
use godot::prelude::*;

/// The player is a single point on the lane's x axis.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Player {
    base: Base<Node2D>,

    #[export]
    #[init(val = 220.0)]
    move_speed: f32,

    #[init(val = -1)]
    facing: i32,

    #[init(val = 100.0)]
    current_hp: f32,
    #[init(val = 100.0)]
    max_hp: f32,

    #[export]
    sprite: OnEditor<Gd<Sprite2D>>,
}

#[godot_api]
impl Player {
    #[func]
    pub fn get_x(&self) -> f32 {
        self.base().get_position().x
    }

    #[func]
    pub fn get_facing(&self) -> i32 {
        self.facing
    }

    #[func]
    pub fn get_hp(&self) -> f32 {
        self.current_hp
    }

    #[func]
    pub fn get_max_hp(&self) -> f32 {
        self.max_hp
    }
}

#[godot_api]
impl INode2D for Player {
    fn ready(&mut self) {
        self.apply_facing();
    }

    fn process(&mut self, delta: f64) {
        let axis = Input::singleton().get_axis("move_left", "move_right");

        if axis > 0.0 {
            self.facing = 1;
        } else if axis < 0.0 {
            self.facing = -1;
        }

        if axis != 0.0 {
            let mut pos = self.base().get_position();
            pos.x += axis * self.move_speed * delta as f32;
            self.base_mut().set_position(pos);
        }

        self.apply_facing();
    }
}

impl Player {
    fn apply_facing(&mut self) {
        let flip = self.facing < 0;
        self.sprite.set_flip_h(flip);
    }
}
