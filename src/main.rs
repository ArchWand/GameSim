mod game;
mod player;

#[cfg(test)]
mod tests;

use game::MancalaState;
use game::Mancala;
use player::human::HumanPlayer;

use crate::game::Game;

fn main() {
    println!("");
    println!("");

    let game: Mancala = Mancala;

    game.run()
}

