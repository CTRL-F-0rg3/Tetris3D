mod board;
mod game;
mod tetromino;
mod renderer;

use brass_engine::{
    run, AppConfig, RenderContext,
    Camera3D, DirectionalLight,
    Key, MouseButton,
    Vec2, Vec3,
    Color, Mesh,
};
use game::{GameState, Phase};
use renderer::TetrisRenderer;

fn main() {
    env_logger::init();

    let mut game        = GameState::new();
    let mut tr          = TetrisRenderer::new();
    let mut cam_yaw:    f32 = 0.0;
    let mut cam_pitch:  f32 = 0.2;
    let mut cam_dist:   f32 = 18.0;
    let mut left_held   = 0.0f32;
    let mut right_held  = 0.0f32;
    let mut down_held   = 0.0f32;

    const REPEAT_DELAY:    f32 = 0.15;
    const REPEAT_INTERVAL: f32 = 0.06;

    run(
        AppConfig { title: "Tetris 3D — Brass Engine".into(), width: 1280, height: 720 },

        // ── on_start — tu mamy ctx, uploadujemy mesh ──────────────────────────
        move |_world, _r2d, r3d, _textures, ctx| {
            tr.cube_mesh_id = r3d.upload_mesh(ctx, &Mesh::cube());

            r3d.camera = Camera3D::new(Vec3::new(0.0, 0.0, cam_dist), Vec3::new(0.0, -2.0, 0.0));
            r3d.camera.fov_y = 55.0;

            r3d.light = DirectionalLight::new(
                Vec3::new(-0.5, -1.0, -0.8),
                Vec3::new(0.9, 0.95, 1.0),
                1.3,
            );
        },

        // ── on_update ─────────────────────────────────────────────────────────
        move |_world, r2d, r3d, _textures, input, dt| {
            let viewport = (1280.0f32, 720.0f32);

            if input.is_key_pressed(Key::KeyR) {
                game = GameState::new();
            }

            if game.phase == Phase::GameOver {
                tr.draw(&game, r2d, r3d, viewport);
                tr.draw_game_over(r2d, viewport);
                return;
            }

            // Logika
            game.update(dt);

            if input.is_key_pressed(Key::ArrowUp) || input.is_key_pressed(Key::KeyX) {
                game.rotate();
            }
            if input.is_key_pressed(Key::Space) {
                game.hard_drop();
            }

            // Lewo
            if input.is_key_pressed(Key::ArrowLeft) {
                game.move_left(); left_held = 0.0;
            } else if input.is_key_down(Key::ArrowLeft) {
                left_held += dt;
                if left_held > REPEAT_DELAY {
                    let i = ((left_held - REPEAT_DELAY) / REPEAT_INTERVAL) as u32;
                    let p = (((left_held - dt) - REPEAT_DELAY).max(0.0) / REPEAT_INTERVAL) as u32;
                    if i > p { game.move_left(); }
                }
            } else { left_held = 0.0; }

            // Prawo
            if input.is_key_pressed(Key::ArrowRight) {
                game.move_right(); right_held = 0.0;
            } else if input.is_key_down(Key::ArrowRight) {
                right_held += dt;
                if right_held > REPEAT_DELAY {
                    let i = ((right_held - REPEAT_DELAY) / REPEAT_INTERVAL) as u32;
                    let p = (((right_held - dt) - REPEAT_DELAY).max(0.0) / REPEAT_INTERVAL) as u32;
                    if i > p { game.move_right(); }
                }
            } else { right_held = 0.0; }

            // Dół
            if input.is_key_pressed(Key::ArrowDown) {
                game.soft_drop(); down_held = 0.0;
            } else if input.is_key_down(Key::ArrowDown) {
                down_held += dt;
                if down_held > REPEAT_DELAY {
                    let i = ((down_held - REPEAT_DELAY) / REPEAT_INTERVAL) as u32;
                    let p = (((down_held - dt) - REPEAT_DELAY).max(0.0) / REPEAT_INTERVAL) as u32;
                    if i > p { game.soft_drop(); }
                }
            } else { down_held = 0.0; }

            // Kamera orbitalna
            if input.is_mouse_down(MouseButton::Right) {
                let d = input.mouse_delta();
                cam_yaw   += d.x * 0.005;
                cam_pitch  = (cam_pitch - d.y * 0.005).clamp(-1.2, 1.2);
            }
            cam_yaw  += input.axis(Key::KeyQ, Key::KeyE) * dt * 1.5;
            cam_dist  = (cam_dist - input.scroll() * 1.5).clamp(8.0, 45.0);
            if input.is_key_pressed(Key::KeyC) { cam_yaw = 0.0; cam_pitch = 0.2; cam_dist = 18.0; }

            let cx = cam_dist * cam_yaw.sin() * cam_pitch.cos();
            let cy = cam_dist * cam_pitch.sin();
            let cz = cam_dist * cam_yaw.cos() * cam_pitch.cos();
            r3d.camera.position = Vec3::new(cx, cy, cz);
            r3d.camera.target   = Vec3::new(0.0, -2.0, 0.0);

            // Rysowanie
            tr.draw(&game, r2d, r3d, viewport);

            let fps = if dt > 0.0 { (1.0 / dt) as u32 } else { 0 };
            r2d.draw_text(
                &format!("FPS:{fps}  PPM=kamera  Q/E=obrót  scroll=zoom  C=reset  R=restart"),
                Vec2::new(10.0, viewport.1 - 22.0), 11.0, Color::rgba(0.35, 0.35, 0.35, 1.0),
            );
        },
    );
}