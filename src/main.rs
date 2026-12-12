mod game;
use crate::game::MancalaState;

fn main() {
    println!("Hello, world!");

    let game_state: MancalaState = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0] };

    println!("{}", game_state);
}
