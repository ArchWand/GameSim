mod game;
mod player;

use game::MancalaState;
use game::Mancala;
use player::Player;

use crate::game::Game;

fn main() {
    println!("Hello, world!");

    // let game_state: MancalaState = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0] };

    // println!("{}", game_state);

    // game.run();

    let game: Mancala = Mancala;

    game.run()
}
