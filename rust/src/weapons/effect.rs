use godot::classes::{AnimatedSprite2D, IAnimatedSprite2D, SpriteFrames};
use godot::prelude::*;

/// A one-shot visual. The weapon configures it, adds it as a child, and the
/// effect frees itself when its animation finishes.
#[derive(GodotClass)]
#[class(init, base=AnimatedSprite2D)]
pub struct Effect {
    base: Base<AnimatedSprite2D>,
}

#[godot_api]
impl Effect {
    pub fn setup(
        &mut self,
        frames: Gd<SpriteFrames>,
        anim: StringName,
        anim_fps: f32,
        scale: Vector2,
        position: Vector2,
        flip_h: bool,
    ) {
        let base_speed = frames.get_animation_speed(&anim);
        let mut frames = frames;
        // Effects are fire-and-forget, so never loop even if the resource does.
        frames.set_animation_loop(&anim, false);

        let mut base = self.base_mut();
        base.set_sprite_frames(&frames);
        base.set_animation(&anim);
        base.set_centered(true);
        base.set_position(position);
        base.set_scale(scale);
        base.set_flip_h(flip_h);
        if anim_fps > 0.0 && base_speed > 0.0 {
            base.set_speed_scale(anim_fps / base_speed as f32);
        }
        base.play();
    }
}

#[godot_api]
impl IAnimatedSprite2D for Effect {
    fn ready(&mut self) {
        let emitter: Gd<AnimatedSprite2D> = self.to_gd().upcast();
        let instance_id = self.base().instance_id();
        emitter.signals().animation_finished().connect(move || {
            if let Ok(mut effect) = Gd::<Effect>::try_from_instance_id(instance_id) {
                effect.bind_mut().on_animation_finished();
            }
        });
    }
}

impl Effect {
    fn on_animation_finished(&mut self) {
        self.base_mut().queue_free();
    }
}
