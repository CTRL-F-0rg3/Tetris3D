use brass_engine::{Renderer2D, Sprite, Color, Vec2, Vec3, Vec4, Mat4, Material, Renderer3D};
use crate::board::{Board, COLS, ROWS};
use crate::game::GameState;
use crate::tetromino::{Tetromino, TetrominoKind};

// ─── Stałe layoutu ────────────────────────────────────────────────────────────

// Rozmiar jednego sześcianu w jednostkach świata 3D
const CELL: f32 = 1.0;

// Środek planszy — przesuwamy żeby była wycentrowana
const BOARD_OFFSET_X: f32 = -(COLS as f32 * CELL * 0.5);
const BOARD_OFFSET_Y: f32 = -(ROWS as f32 * CELL * 0.5);

// ─── Publiczne API ────────────────────────────────────────────────────────────

pub struct TetrisRenderer {
    pub cube_mesh_id: u64,
}

impl TetrisRenderer {
    pub fn new() -> Self {
        Self { cube_mesh_id: 0 }
    }

    /// Wywoływane w on_start po uzyskaniu dostępu do renderera
    pub fn init(&mut self, r3d: &mut Renderer3D, ctx: &brass_engine::RenderContext) {
        self.cube_mesh_id = r3d.upload_mesh(ctx, &brass_engine::Mesh::cube());
    }

    /// Główna funkcja rysowania — wywoływana w on_update
    pub fn draw(
        &self,
        state:    &GameState,
        r2d:      &mut Renderer2D,
        r3d:      &mut Renderer3D,
        viewport: (f32, f32),
    ) {
        self.draw_board_grid(r3d);
        self.draw_locked_cells(&state.board, r3d);
        self.draw_ghost(&state, r3d);
        self.draw_current(&state.current, r3d, false);
        self.draw_hud(state, r2d, viewport);
        self.draw_next_piece(&state.next, r2d);
    }

    pub fn draw_game_over(&self, r2d: &mut Renderer2D, viewport: (f32, f32)) {
        let (w, h) = viewport;
        // Ciemne nakładki
        r2d.draw_rect(Vec2::ZERO, Vec2::new(w, h), Color::rgba(0.0,0.0,0.0,0.6), true);
        r2d.draw_text("GAME OVER", Vec2::new(w*0.5 - 80.0, h*0.5 - 20.0), 32.0, Color::RED);
        r2d.draw_text("R — restart", Vec2::new(w*0.5 - 55.0, h*0.5 + 20.0), 18.0, Color::WHITE);
    }
}

// ─── Wewnętrzne funkcje rysowania ─────────────────────────────────────────────

impl TetrisRenderer {
    /// Rysuje kratę planszy — neonowe linie
    fn draw_board_grid(&self, r3d: &mut Renderer3D) {
        // Ramka planszy jako przezroczysty prostopadłościan
        let board_w = COLS as f32 * CELL;
        let board_h = ROWS as f32 * CELL;
        let cx = BOARD_OFFSET_X + board_w * 0.5;
        let cy = BOARD_OFFSET_Y + board_h * 0.5;

        // Ściany boczne (przezroczyste szkło)
        let wall_mat = Material {
            albedo:     Vec4::new(0.3, 0.6, 1.0, 0.08),
            texture_id: None,
            metallic:   0.0,
            roughness:  0.1,
        };

        // Lewa ściana
        r3d.draw_mesh(
            self.cube_mesh_id,
            Mat4::from_scale_rotation_translation(
                Vec3::new(0.05, board_h, 1.0),
                brass_engine::Quat::IDENTITY,
                Vec3::new(BOARD_OFFSET_X - 0.05, cy, 0.0),
            ),
            wall_mat.clone(),
        );
        // Prawa ściana
        r3d.draw_mesh(
            self.cube_mesh_id,
            Mat4::from_scale_rotation_translation(
                Vec3::new(0.05, board_h, 1.0),
                brass_engine::Quat::IDENTITY,
                Vec3::new(BOARD_OFFSET_X + board_w + 0.05, cy, 0.0),
            ),
            wall_mat.clone(),
        );
        // Podłoga
        r3d.draw_mesh(
            self.cube_mesh_id,
            Mat4::from_scale_rotation_translation(
                Vec3::new(board_w + 0.2, 0.05, 1.0),
                brass_engine::Quat::IDENTITY,
                Vec3::new(cx, BOARD_OFFSET_Y - 0.05, 0.0),
            ),
            wall_mat,
        );
    }

    /// Rysuje zablokowane komórki na planszy
    fn draw_locked_cells(&self, board: &Board, r3d: &mut Renderer3D) {
        for row in 0..ROWS as usize {
            for col in 0..COLS as usize {
                if let Some(kind) = board.cells[row][col] {
                    self.draw_glass_cube(r3d, col as i32, row as i32, kind, 0.85, false);
                }
            }
        }
    }

    /// Rysuje aktywny klocek
    fn draw_current(&self, t: &Tetromino, r3d: &mut Renderer3D, is_ghost: bool) {
        for [col, row] in t.world_cells() {
            if row >= 0 {
                self.draw_glass_cube(r3d, col, row, t.kind,
                    if is_ghost { 0.15 } else { 0.7 },
                    is_ghost,
                );
            }
        }
    }

    /// Rysuje ghost piece (cień lądowania)
    fn draw_ghost(&self, state: &GameState, r3d: &mut Renderer3D) {
        let ghost_row = state.board.ghost_row(&state.current);
        if ghost_row == state.current.row { return; }
        let ghost = state.current.moved(0, ghost_row - state.current.row);
        self.draw_current(&ghost, r3d, true);
    }

    /// Jeden szklany sześcian na pozycji (col, row) planszy
    fn draw_glass_cube(
        &self,
        r3d:     &mut Renderer3D,
        col:     i32,
        row:     i32,
        kind:    TetrominoKind,
        alpha:   f32,
        ghost:   bool,
    ) {
        let c = kind.color();
        let x = BOARD_OFFSET_X + col as f32 * CELL + CELL * 0.5;
        let y = BOARD_OFFSET_Y + row as f32 * CELL + CELL * 0.5;

        let mat = Material {
            albedo:     Vec4::new(c.x, c.y, c.z, alpha),
            texture_id: None,
            metallic:   if ghost { 0.0 } else { 0.3 },
            roughness:  if ghost { 0.9 } else { 0.05 },
        };

        let scale = if ghost { CELL * 0.95 } else { CELL * 0.92 };

        r3d.draw_mesh(
            self.cube_mesh_id,
            Mat4::from_scale_rotation_translation(
                Vec3::splat(scale),
                brass_engine::Quat::IDENTITY,
                Vec3::new(x, y, 0.0),
            ),
            mat,
        );
    }

    // ── HUD ───────────────────────────────────────────────────────────────────

    fn draw_hud(&self, state: &GameState, r2d: &mut Renderer2D, viewport: (f32, f32)) {
        let (w, _h) = viewport;
        let x = w - 200.0;

        // Panel HUD
        r2d.draw_rect(
            Vec2::new(x - 10.0, 10.0),
            Vec2::new(190.0, 200.0),
            Color::rgba(0.0, 0.0, 0.0, 0.5),
            true,
        );
        r2d.draw_rect_ex(
            Vec2::new(x - 10.0, 10.0),
            Vec2::new(190.0, 200.0),
            Color::rgba(0.3, 0.6, 1.0, 0.4),
            false,
            1.0,
        );

        r2d.draw_text("SCORE",  Vec2::new(x, 20.0),  14.0, Color::rgba(0.5, 0.8, 1.0, 1.0));
        r2d.draw_text(&format!("{}", state.score), Vec2::new(x, 40.0), 20.0, Color::WHITE);

        r2d.draw_text("LEVEL",  Vec2::new(x, 75.0),  14.0, Color::rgba(0.5, 0.8, 1.0, 1.0));
        r2d.draw_text(&format!("{}", state.level), Vec2::new(x, 95.0), 20.0, Color::WHITE);

        r2d.draw_text("LINES",  Vec2::new(x, 130.0), 14.0, Color::rgba(0.5, 0.8, 1.0, 1.0));
        r2d.draw_text(&format!("{}", state.lines), Vec2::new(x, 150.0), 20.0, Color::WHITE);

        // Sterowanie
        r2d.draw_text("← → ruch",    Vec2::new(x, 185.0), 12.0, Color::rgba(0.6,0.6,0.6,1.0));
        r2d.draw_text("↑ rotacja",   Vec2::new(x, 200.0), 12.0, Color::rgba(0.6,0.6,0.6,1.0));
        r2d.draw_text("↓ soft drop", Vec2::new(x, 215.0), 12.0, Color::rgba(0.6,0.6,0.6,1.0));
        r2d.draw_text("SPACE hard",  Vec2::new(x, 230.0), 12.0, Color::rgba(0.6,0.6,0.6,1.0));
    }

    /// Podgląd następnego klocka (2D w HUD)
    fn draw_next_piece(&self, next: &Tetromino, r2d: &mut Renderer2D) {
        let base_x = 30.0f32;
        let base_y = 30.0f32;
        let cell_px = 28.0f32;

        r2d.draw_rect(
            Vec2::new(base_x - 5.0, base_y - 5.0),
            Vec2::new(cell_px * 5.0, cell_px * 4.0),
            Color::rgba(0.0, 0.0, 0.0, 0.5),
            true,
        );
        r2d.draw_rect_ex(
            Vec2::new(base_x - 5.0, base_y - 5.0),
            Vec2::new(cell_px * 5.0, cell_px * 4.0),
            Color::rgba(0.3, 0.6, 1.0, 0.4),
            false, 1.0,
        );

        r2d.draw_text("NEXT", Vec2::new(base_x, base_y - 4.0), 11.0, Color::rgba(0.5,0.8,1.0,1.0));

        let c = next.kind.color();
        let color = Color::rgba(c.x, c.y, c.z, 0.9);

        for [dc, dr] in next.kind.cells() {
            let px = base_x + (dc + 2) as f32 * cell_px;
            let py = base_y + 16.0 + (dr + 1) as f32 * cell_px;
            r2d.draw_rect(
                Vec2::new(px, py),
                Vec2::new(cell_px - 2.0, cell_px - 2.0),
                color,
                true,
            );
            r2d.draw_rect_ex(
                Vec2::new(px, py),
                Vec2::new(cell_px - 2.0, cell_px - 2.0),
                Color::rgba(1.0, 1.0, 1.0, 0.3),
                false, 1.0,
            );
        }
    }
}
