use godot::classes::{ITileMapLayer, TileMapLayer};
use godot::prelude::*;

/// Keeps a small, camera-centered strip of lane tiles alive.
///
/// The TileMapLayer's TileSet and atlas coordinates are authored in the
/// editor. Only the visible cell window is managed here.
#[derive(GodotClass)]
#[class(init, base=TileMapLayer)]
pub struct WorldTiles {
    base: Base<TileMapLayer>,

    #[export]
    #[init(val = 0)]
    pub source_id: i32,

    #[export]
    pub border_tile: Vector2i,

    #[export]
    pub fill_tile: Vector2i,

    #[export]
    #[init(val = 5)]
    pub rows_each_side: i32,

    #[export]
    #[init(val = 360.0)]
    pub view_reach: f32,

    #[export]
    #[init(val = 4)]
    pub erase_margin: i32,

    #[export]
    #[init(val = 32)]
    pub tile_size: i32,

    /// Plain TileMapLayer used only for the bottom foreground border.
    #[export]
    foreground_layer: OnEditor<Gd<TileMapLayer>>,

    min_col: i32,
    max_col: i32,
    painted: bool,
}

#[godot_api]
impl ITileMapLayer for WorldTiles {
    fn ready(&mut self) {
        self.base_mut().clear();
        self.foreground_layer.clear();
        self.painted = false;
    }

    fn process(&mut self, _delta: f64) {
        let Some(viewport) = self.base().get_viewport() else {
            return;
        };
        let Some(camera) = viewport.get_camera_2d() else {
            return;
        };

        self.base_mut().set_z_index(-10);
        self.foreground_layer.set_z_index(10);

        let cam_x = camera.get_global_position().x;
        let tile_size = self.tile_size.max(1) as f32;
        let left = ((cam_x - self.view_reach) / tile_size).floor() as i32;
        let right = ((cam_x + self.view_reach) / tile_size).floor() as i32;

        if !self.painted {
            for col in left..=right {
                self.paint_column(col);
            }
            self.min_col = left;
            self.max_col = right;
            self.painted = true;
            return;
        }

        while self.min_col > left {
            self.min_col -= 1;
            self.paint_column(self.min_col);
        }
        while self.max_col < right {
            self.max_col += 1;
            self.paint_column(self.max_col);
        }

        let erase_before = left.saturating_sub(self.erase_margin.max(0));
        while self.min_col < erase_before {
            self.erase_column(self.min_col);
            self.min_col += 1;
        }

        let erase_after = right.saturating_add(self.erase_margin.max(0));
        while self.max_col > erase_after {
            self.erase_column(self.max_col);
            self.max_col -= 1;
        }
    }
}

impl WorldTiles {
    fn paint_column(&mut self, col: i32) {
        let rows = self.rows_each_side.max(0);
        let source_id = self.source_id;
        let border_tile = self.border_tile;
        let fill_tile = self.fill_tile;
        {
            let mut layer = self.base_mut();
            for row in -rows..=rows {
                if row == 1 {
                    continue;
                }
                let atlas_coords = if row == -1 { border_tile } else { fill_tile };
                layer
                    .set_cell_ex(Vector2i::new(col, row))
                    .source_id(source_id)
                    .atlas_coords(atlas_coords)
                    .alternative_tile(0)
                    .done();
            }
        }

        self.foreground_layer
            .set_cell_ex(Vector2i::new(col, 1))
            .source_id(source_id)
            .atlas_coords(border_tile)
            .alternative_tile(0)
            .done();
    }

    fn erase_column(&mut self, col: i32) {
        let rows = self.rows_each_side.max(0);
        {
            let mut layer = self.base_mut();
            for row in -rows..=rows {
                if row == 1 {
                    continue;
                }
                layer.erase_cell(Vector2i::new(col, row));
            }
        }
        self.foreground_layer.erase_cell(Vector2i::new(col, 1));
    }
}
