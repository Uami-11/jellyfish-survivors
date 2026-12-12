use godot::classes::{Font, INode2D, Node2D};
use godot::global::randf_range;
use godot::prelude::*;

use crate::core::autoload;

#[derive(Clone, Copy)]
enum DamageTier {
    White,
    Yellow,
    Orange,
}

struct ActiveNumber {
    x: f32,
    y: f32,
    text: GString,
    age: f32,
    lifetime: f32,
    tier: DamageTier,
}

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct DamageNumbers {
    base: Base<Node2D>,

    #[export]
    font: OnEditor<Gd<Font>>,

    #[export]
    #[init(val = 8)]
    font_size: i32,

    #[export]
    #[init(val = 0.6)]
    lifetime: f32,

    #[export]
    #[init(val = 30.0)]
    rise_speed: f32,

    #[export]
    #[init(val = 64)]
    max_active: i32,

    #[export]
    #[init(val = 25.0)]
    yellow_threshold: f32,

    #[export]
    #[init(val = 60.0)]
    orange_threshold: f32,

    active: Vec<ActiveNumber>,
}

#[godot_api]
impl DamageNumbers {
    #[func]
    pub fn spawn_debug_number(&mut self, x: f32, amount: f32) {
        self.add_number(x, amount);
        self.base_mut().queue_redraw();
    }
}

#[godot_api]
impl INode2D for DamageNumbers {
    fn ready(&mut self) {
        autoload::events(&self.base())
            .signals()
            .damage_dealt()
            .connect_other(self, Self::on_damage_dealt);
    }

    fn process(&mut self, delta: f64) {
        if self.active.is_empty() {
            return;
        }

        let delta = delta as f32;
        for number in &mut self.active {
            number.age += delta;
            let progress = (number.age / number.lifetime.max(0.001)).clamp(0.0, 1.0);
            number.y -= self.rise_speed * (1.0 - progress * 0.5) * delta;
        }
        self.active.retain(|number| number.age < number.lifetime);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        for number in &self.active {
            let position = Vector2::new(number.x.round(), number.y.round());
            let fade_start = number.lifetime * (2.0 / 3.0);
            let alpha = if number.age <= fade_start {
                1.0
            } else {
                1.0 - (number.age - fade_start) / (number.lifetime - fade_start).max(0.001)
            };

            self.base()
                .draw_string_ex(&*self.font, position + Vector2::new(1.0, 1.0), &number.text)
                .font_size(self.font_size)
                .modulate(Color::from_rgba(0.0, 0.0, 0.0, alpha))
                .done();
            self.base()
                .draw_string_ex(&*self.font, position, &number.text)
                .font_size(self.font_size)
                .modulate(Self::tier_color(number.tier, alpha))
                .done();
        }
    }
}

impl DamageNumbers {
    fn on_damage_dealt(&mut self, x: f32, amount: f32) {
        self.add_number(x, amount);
        self.base_mut().queue_redraw();
    }

    fn add_number(&mut self, x: f32, amount: f32) {
        let amount = amount.max(1.0);
        let number = ActiveNumber {
            x: x + randf_range(-6.0, 6.0) as f32,
            y: -20.0,
            text: Self::format_amount(amount),
            age: 0.0,
            lifetime: self.lifetime.max(0.05),
            tier: if amount >= self.orange_threshold {
                DamageTier::Orange
            } else if amount >= self.yellow_threshold {
                DamageTier::Yellow
            } else {
                DamageTier::White
            },
        };

        let max_active = self.max_active.max(1) as usize;
        if self.active.len() >= max_active {
            self.active.remove(0);
        }
        self.active.push(number);
    }

    fn format_amount(amount: f32) -> GString {
        if amount >= 1000.0 {
            GString::from(format!("{:.1}k", amount / 1000.0).as_str())
        } else {
            GString::from((amount.round() as i32).max(1).to_string().as_str())
        }
    }

    fn tier_color(tier: DamageTier, alpha: f32) -> Color {
        let rgb = match tier {
            DamageTier::White => Color::WHITE,
            DamageTier::Yellow => Color::from_rgba(1.0, 0.9, 0.15, 1.0),
            DamageTier::Orange => Color::from_rgba(1.0, 0.45, 0.08, 1.0),
        };
        Color::from_rgba(rgb.r, rgb.g, rgb.b, alpha)
    }
}
