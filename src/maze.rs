use std::fs;

pub struct Maze {
    pub grid: Vec<Vec<char>>, // grid[row][col]
    pub rows: usize,
    pub cols: usize,
}

impl Maze {
    pub fn load_from_file(path: &str) -> Self {
        let txt = fs::read_to_string(path).expect("No se pudo leer el maze.txt");
        let mut grid: Vec<Vec<char>> = Vec::new();
        for line in txt.lines() {
            grid.push(line.chars().collect());
        }
        let rows = grid.len();
        let cols = if rows > 0 { grid[0].len() } else { 0 };
        Self { grid, rows, cols }
    }

    /// Devuelve true si la celda es sólida (pared). La meta 'E' NO es pared.
    pub fn is_solid(&self, row: isize, col: isize) -> bool {
        if row < 0 || col < 0 { return true; }
        let (r, c) = (row as usize, col as usize);
        if r >= self.rows || c >= self.cols { return true; }
        match self.grid[r][c] {
            ' ' => false, // vacío
            'E' => false, // meta: transitable
            _   => true,  // cualquier otro carácter = pared
        }
    }

    /// Saber si una celda es meta.
    pub fn is_goal(&self, row: isize, col: isize) -> bool {
        if row < 0 || col < 0 { return false; }
        let (r, c) = (row as usize, col as usize);
        if r >= self.rows || c >= self.cols { return false; }
        self.grid[r][c] == 'E'
    }
}
