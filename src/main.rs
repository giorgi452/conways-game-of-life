use crate::game::Game;
use std::thread::sleep;
use std::time::Duration;

pub mod game;

fn main() {
    let game = Game::new(280, 100, '*', ' ');
    let mut grid: Vec<Vec<u8>> = vec![vec![0u8; game.width]; game.height];
    Game::randomize(&mut grid);

    loop {
        Game::render(game, &grid);
        Game::step(&mut grid);
        sleep(Duration::from_millis(1000));
    }
}
