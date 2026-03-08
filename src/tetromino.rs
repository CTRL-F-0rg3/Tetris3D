use brass_engine::Vec3;

// ─── Typy ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TetrominoKind {
    I, O, T, S, Z, J, L,
}

impl TetrominoKind {
    pub const ALL: [TetrominoKind; 7] = [
        TetrominoKind::I, TetrominoKind::O, TetrominoKind::T,
        TetrominoKind::S, TetrominoKind::Z, TetrominoKind::J,
        TetrominoKind::L,
    ];

    /// Kolor neonowy per klocek (RGB)
    pub fn color(self) -> Vec3 {
        match self {
            TetrominoKind::I => Vec3::new(0.0, 1.0, 1.0),   // cyan
            TetrominoKind::O => Vec3::new(1.0, 1.0, 0.0),   // yellow
            TetrominoKind::T => Vec3::new(0.8, 0.0, 1.0),   // purple
            TetrominoKind::S => Vec3::new(0.0, 1.0, 0.2),   // green
            TetrominoKind::Z => Vec3::new(1.0, 0.1, 0.1),   // red
            TetrominoKind::J => Vec3::new(0.1, 0.3, 1.0),   // blue
            TetrominoKind::L => Vec3::new(1.0, 0.5, 0.0),   // orange
        }
    }

    /// Kształt jako lista (col, row) offsetów, rotacja 0
    pub fn cells(self) -> [[i32; 2]; 4] {
        match self {
            TetrominoKind::I => [[-1,0],[0,0],[1,0],[2,0]],
            TetrominoKind::O => [[0,0],[1,0],[0,1],[1,1]],
            TetrominoKind::T => [[-1,0],[0,0],[1,0],[0,1]],
            TetrominoKind::S => [[0,0],[1,0],[-1,1],[0,1]],
            TetrominoKind::Z => [[-1,0],[0,0],[0,1],[1,1]],
            TetrominoKind::J => [[-1,0],[0,0],[1,0],[-1,1]],
            TetrominoKind::L => [[-1,0],[0,0],[1,0],[1,1]],
        }
    }
}

// ─── Tetromino (aktywny klocek) ────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Tetromino {
    pub kind:     TetrominoKind,
    pub col:      i32,   // pozycja centrum na planszy (0..9)
    pub row:      i32,   // pozycja centrum (0 = góra)
    pub rotation: u8,    // 0..3
}

impl Tetromino {
    pub fn new(kind: TetrominoKind) -> Self {
        Self { kind, col: 4, row: 0, rotation: 0 }
    }

    pub fn random() -> Self {
        let idx = (pseudo_random() % 7) as usize;
        Self::new(TetrominoKind::ALL[idx])
    }

    /// Absolutne pozycje komórek na planszy
    pub fn world_cells(&self) -> [[i32; 2]; 4] {
        let base = self.kind.cells();
        let mut out = [[0i32; 2]; 4];
        for (i, [dc, dr]) in base.iter().enumerate() {
            let [rc, rr] = rotate(*dc, *dr, self.rotation);
            out[i] = [self.col + rc, self.row + rr];
        }
        out
    }

    pub fn rotated(&self) -> Self {
        Self { rotation: (self.rotation + 1) % 4, ..self.clone() }
    }

    pub fn moved(&self, dc: i32, dr: i32) -> Self {
        Self { col: self.col + dc, row: self.row + dr, ..self.clone() }
    }
}

fn rotate(c: i32, r: i32, rot: u8) -> [i32; 2] {
    match rot % 4 {
        0 => [c,  r],
        1 => [-r, c],
        2 => [-c,-r],
        3 => [r, -c],
        _ => unreachable!(),
    }
}

// Prosty LCG — nie potrzebujemy rand crate
static mut SEED: u64 = 12345;
fn pseudo_random() -> u64 {
    unsafe {
        SEED = SEED.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (SEED >> 33) % 7
    }
}
