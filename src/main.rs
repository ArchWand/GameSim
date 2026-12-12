mod game;
mod player;

#[cfg(test)]
mod tests;

use game::MancalaState;
use game::Mancala;
use player::Player;

use crate::game::Game;

fn main() {
    println!("");
    println!("");

    let game: Mancala = Mancala;

    game.run()
}

