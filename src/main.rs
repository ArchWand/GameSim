mod game;
mod player;

use game::MancalaState;
use game::Mancala;
use player::Player;

use crate::game::Game;

fn main() {
    println!("Hello, world!");

    let game: Mancala = Mancala;

    game.run()
}
