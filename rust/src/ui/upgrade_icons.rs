use godot::classes::control::MouseFilter;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::{Control, IControl, Node, Texture2D, TextureRect};
use godot::prelude::*;

use crate::core::autoload;

/// Cursor state for the icon strip. Kept separate from the node so the wrap
/// rules can be unit tested without a running engine.
#[derive(Clone, Copy, Default)]
struct Layout {
    icon: Vector2,
    gap: Vector2,
    origin: Vector2,
    right_edge: f32,
    top_bottom: f32,
    bottom_top: f32,
    bottom_edge: f32,
    cursor: Vector2,
    below_lane: bool,
}

impl Layout {
    /// Returns the position for the next icon, advancing the cursor. `None` means
    /// the strip has run out of vertical room.
    fn take(&mut self) -> Option<Vector2> {
        if self.cursor.x + self.icon.x > self.right_edge {
            self.cursor.x = self.origin.x;
            self.cursor.y += self.icon.y + self.gap.y;
        }

        if !self.below_lane && self.cursor.y + self.icon.y > self.top_bottom {
            self.below_lane = true;
            self.cursor.x = self.origin.x;
            self.cursor.y = self.bottom_top;
        }

        if self.cursor.y + self.icon.y > self.bottom_edge {
            return None;
        }

        let position = self.cursor;
        self.cursor.x += self.icon.x + self.gap.x;
        Some(position)
    }
}

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct UpgradeIcons {
    base: Base<Control>,

    #[export]
    #[init(val = Vector2::new(16.0, 16.0))]
    icon_size: Vector2,

    #[export]
    #[init(val = Vector2::new(2.0, 2.0))]
    gap: Vector2,

    #[export]
    #[init(val = Vector2::new(8.0, 20.0))]
    origin: Vector2,

    #[export]
    #[init(val = 4.0)]
    right_margin: f32,

    #[export]
    #[init(val = 87.0)]
    top_band_bottom: f32,

    #[export]
    #[init(val = 183.0)]
    bottom_band_top: f32,

    drawn: usize,
    truncated: bool,
    layout: Layout,
}

#[godot_api]
impl IControl for UpgradeIcons {
    fn ready(&mut self) {
        self.base_mut().set_mouse_filter(MouseFilter::IGNORE);
        self.reset_layout();
    }

    fn process(&mut self, _delta: f64) {
        if self.layout.bottom_edge <= 0.0 {
            self.reset_layout();
        }

        let history_len = autoload::run_state(&self.base())
            .bind()
            .upgrade_history()
            .len();

        if history_len < self.drawn {
            self.clear_icons();
            self.drawn = 0;
            self.truncated = false;
            self.reset_layout();
        }

        while self.drawn < history_len {
            let id = {
                let state = autoload::run_state(&self.base());
                let state = state.bind();
                match state.upgrade_history().get(self.drawn) {
                    Some(id) => id.clone(),
                    None => break,
                }
            };

            let texture = autoload::upgrade_pool(&self.base()).bind().icon_for(&id);
            match texture {
                Some(texture) => match self.layout.take() {
                    Some(position) => self.spawn_icon(&texture, position),
                    None => {
                        if !self.truncated {
                            self.truncated = true;
                            godot_warn!(
                                "UpgradeIcons: no room left below the lane; further icons are hidden"
                            );
                        }
                    }
                },
                None => {
                    godot_warn!("UpgradeIcons: no icon found for upgrade id \"{id}\"");
                }
            }

            self.drawn += 1;
        }
    }
}

impl UpgradeIcons {
    fn reset_layout(&mut self) {
        let view = self.base().get_viewport_rect().size;
        self.layout = Layout {
            icon: self.icon_size,
            gap: self.gap,
            origin: self.origin,
            right_edge: view.x - self.right_margin,
            top_bottom: self.top_band_bottom,
            bottom_top: self.bottom_band_top,
            bottom_edge: view.y,
            cursor: self.origin,
            below_lane: false,
        };
    }

    fn clear_icons(&mut self) {
        let children: Vec<Gd<Node>> = self.base().get_children().iter_shared().collect();
        for child in children {
            child.free();
        }
    }

    fn spawn_icon(&mut self, texture: &Gd<Texture2D>, position: Vector2) {
        let mut icon = TextureRect::new_alloc();
        // Remove the texture-size minimum before setting the size, otherwise
        // `set_size` is clamped to the texture's original dimensions.
        icon.set_expand_mode(ExpandMode::IGNORE_SIZE);
        icon.set_texture(Some(texture));
        icon.set_position(position);
        icon.set_size(self.icon_size);
        icon.set_stretch_mode(StretchMode::SCALE);
        icon.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&icon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        Layout {
            icon: Vector2::new(16.0, 16.0),
            gap: Vector2::new(2.0, 2.0),
            origin: Vector2::new(8.0, 20.0),
            right_edge: 476.0,
            top_bottom: 87.0,
            bottom_top: 183.0,
            bottom_edge: 270.0,
            cursor: Vector2::new(8.0, 20.0),
            below_lane: false,
        }
    }

    #[test]
    fn first_icon_sits_at_origin() {
        let mut layout = layout();
        assert_eq!(layout.take(), Some(Vector2::new(8.0, 20.0)));
    }

    #[test]
    fn rows_wrap_back_to_the_left() {
        let mut layout = layout();
        let positions: Vec<Vector2> = (0..27).filter_map(|_| layout.take()).collect();

        assert_eq!(positions[26], Vector2::new(8.0, 38.0));
        assert!(!layout.below_lane);
    }

    #[test]
    fn strip_skips_the_lane_after_the_top_band() {
        let mut layout = layout();
        let positions: Vec<Vector2> = (0..79).filter_map(|_| layout.take()).collect();

        // 26 icons per row, 3 rows fit above the top border.
        assert_eq!(positions[26], Vector2::new(8.0, 38.0));
        assert_eq!(positions[52], Vector2::new(8.0, 56.0));
        assert_eq!(positions[78], Vector2::new(8.0, 183.0));
        assert!(layout.below_lane);
    }

    #[test]
    fn strip_stops_at_the_bottom_edge() {
        let mut layout = layout();
        layout.below_lane = true;
        layout.cursor = Vector2::new(8.0, 255.0);

        assert_eq!(layout.take(), None);
    }
}
