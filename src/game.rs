use rand::{Rng, SeedableRng, rngs::SmallRng};
use std::io::{self, Write};

#[derive(Copy, Clone, Debug)]
pub struct Game {
    pub width: usize,
    pub height: usize,
    pub al_char: char,
    pub de_char: char,
}

impl Game {
    pub fn new(width: usize, height: usize, al_char: char, de_char: char) -> Self {
        Self {
            width,
            height,
            al_char,
            de_char,
        }
    }

    pub fn randomize(grid: &mut [Vec<u8>]) {
        let mut rng = SmallRng::seed_from_u64(0xDEADBEEF);
        for row in grid.iter_mut() {
            for cell in row.iter_mut() {
                *cell = rng.random_ratio(1, 5) as u8; 
            }
        }
    }

    pub fn step(grid: &mut [Vec<u8>]) {
        let height = grid.len();
        let width = grid[0].len();
        let current = grid.to_vec();

        for y in 0..height {
            for x in 0..width {
                let neighbours = Self::count_neighbours(&current, x, y, width, height);
                grid[y][x] = match (current[y][x], neighbours) {
                    (1, 2) | (1, 3) => 1,
                    (0, 3) => 1,
                    _ => 0,
                }
            }
        }
    }

    #[inline]
    fn count_neighbours(grid: &[Vec<u8>], x: usize, y: usize, width: usize, height: usize) -> u8 {
        let mut count = 0u8;
        let x_i = x as isize;
        let y_i = y as isize;

        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x_i + dx;
                let ny = y_i + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < width && (ny as usize) < height {
                    count += grid[ny as usize][nx as usize];
                }
            }
        }
        count
    }

    pub fn render(game: Game, grid: &[Vec<u8>]) {
        print!("\x1B[2J\x1B[H");

        for row in grid {
            for &cell in row {
                print!(
                    "{}",
                    if cell == 1 {
                        game.al_char
                    } else {
                        game.de_char
                    }
                );
            }
            println!();
        }
        io::stdout().flush().unwrap();
    }
}
