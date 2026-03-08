use crate::board::{Board, COLS, ROWS};
use crate::tetromino::Tetromino;

// ─── Stan gry ─────────────────────────────────────────────────────────────────

#[derive(PartialEq)]
pub enum Phase { Playing, GameOver }

pub struct GameState {
    pub board:       Board,
    pub current:     Tetromino,
    pub next:        Tetromino,
    pub score:       u32,
    pub level:       u32,
    pub lines:       u32,
    pub phase:       Phase,

    drop_timer:  f32,   // czas do automatycznego spadku
    drop_speed:  f32,   // sekundy na krok (zmniejsza się z poziomem)

    // Input debounce
    pub move_timer:  f32,
    pub move_repeat: f32,
}

impl GameState {
    pub fn new() -> Self {
        let current = Tetromino::random();
        let next    = Tetromino::random();
        Self {
            board:       Board::new(),
            current,
            next,
            score:       0,
            level:       1,
            lines:       0,
            phase:       Phase::Playing,
            drop_timer:  0.0,
            drop_speed:  0.8,
            move_timer:  0.0,
            move_repeat: 0.0,
        }
    }

    // ── Update ────────────────────────────────────────────────────────────────

    pub fn update(&mut self, dt: f32) {
        if self.phase == Phase::GameOver { return; }

        self.drop_timer += dt;
        if self.drop_timer >= self.drop_speed {
            self.drop_timer = 0.0;
            self.step_down();
        }
    }

    // ── Input actions ─────────────────────────────────────────────────────────

    pub fn move_left(&mut self) {
        let moved = self.current.moved(-1, 0);
        if self.board.fits(&moved) { self.current = moved; }
    }

    pub fn move_right(&mut self) {
        let moved = self.current.moved(1, 0);
        if self.board.fits(&moved) { self.current = moved; }
    }

    pub fn rotate(&mut self) {
        // Wall kick — próbuj przesunąć jeśli rotacja koliduje ze ścianą
        let rotated = self.current.rotated();
        for offset in [0, -1, 1, -2, 2] {
            let kicked = rotated.moved(offset, 0);
            if self.board.fits(&kicked) {
                self.current = kicked;
                return;
            }
        }
    }

    pub fn soft_drop(&mut self) {
        self.step_down();
        self.score += 1;
    }

    pub fn hard_drop(&mut self) {
        let ghost_row = self.board.ghost_row(&self.current);
        let distance  = ghost_row - self.current.row;
        self.score   += distance as u32 * 2;
        self.current  = self.current.moved(0, distance);
        self.lock_and_spawn();
    }

    // ── Wewnętrzne ────────────────────────────────────────────────────────────

    fn step_down(&mut self) {
        let dropped = self.current.moved(0, 1);
        if self.board.fits(&dropped) {
            self.current = dropped;
        } else {
            self.lock_and_spawn();
        }
    }

    fn lock_and_spawn(&mut self) {
        self.board.lock(&self.current);

        let cleared = self.board.clear_lines();
        self.lines += cleared;
        self.score += score_for_lines(cleared, self.level);

        // Level co 10 linii
        self.level     = self.lines / 10 + 1;
        self.drop_speed = (0.8 - (self.level as f32 - 1.0) * 0.07).max(0.05);

        self.current = std::mem::replace(&mut self.next, Tetromino::random());

        if !self.board.fits(&self.current) {
            self.phase = Phase::GameOver;
        }
    }
}

fn score_for_lines(lines: u32, level: u32) -> u32 {
    let base = match lines {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    base * level
}
