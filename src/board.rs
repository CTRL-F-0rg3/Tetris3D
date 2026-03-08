use crate::tetromino::{Tetromino, TetrominoKind};

pub const COLS: i32 = 10;
pub const ROWS: i32 = 20;

/// Komórka planszy — None = pusta, Some = kolor klocka który ją wypełnił
pub type Cell = Option<TetrominoKind>;

pub struct Board {
    pub cells: [[Cell; COLS as usize]; ROWS as usize],
}

impl Board {
    pub fn new() -> Self {
        Self { cells: [[None; COLS as usize]; ROWS as usize] }
    }

    pub fn get(&self, col: i32, row: i32) -> Cell {
        if col < 0 || col >= COLS || row < 0 || row >= ROWS {
            return None;
        }
        self.cells[row as usize][col as usize]
    }

    pub fn is_occupied(&self, col: i32, row: i32) -> bool {
        if col < 0 || col >= COLS || row >= ROWS { return true; }
        if row < 0 { return false; }
        self.cells[row as usize][col as usize].is_some()
    }

    /// Sprawdź czy tetromino może zająć daną pozycję
    pub fn fits(&self, t: &Tetromino) -> bool {
        t.world_cells().iter().all(|[c, r]| !self.is_occupied(*c, *r))
    }

    /// Zablokuj klocek na planszy
    pub fn lock(&mut self, t: &Tetromino) {
        for [c, r] in t.world_cells() {
            if r >= 0 && r < ROWS && c >= 0 && c < COLS {
                self.cells[r as usize][c as usize] = Some(t.kind);
            }
        }
    }

    /// Usuń pełne linie, zwróć ile usunięto
    pub fn clear_lines(&mut self) -> u32 {
        let mut cleared = 0u32;
        let mut new_cells = [[None; COLS as usize]; ROWS as usize];
        let mut write_row = ROWS as usize - 1;

        for row in (0..ROWS as usize).rev() {
            let full = self.cells[row].iter().all(|c| c.is_some());
            if full {
                cleared += 1;
            } else {
                new_cells[write_row] = self.cells[row];
                if write_row > 0 { write_row -= 1; }
            }
        }

        self.cells = new_cells;
        cleared
    }

    /// Ghost piece — najniższa pozycja gdzie klocek może wylądować
    pub fn ghost_row(&self, t: &Tetromino) -> i32 {
        let mut ghost = t.clone();
        loop {
            let dropped = ghost.moved(0, 1);
            if self.fits(&dropped) {
                ghost = dropped;
            } else {
                break;
            }
        }
        ghost.row
    }

    pub fn is_game_over(&self) -> bool {
        // Jeśli cokolwiek w pierwszych 2 rzędach — koniec
        self.cells[0].iter().any(|c| c.is_some())
            || self.cells[1].iter().any(|c| c.is_some())
    }
}
