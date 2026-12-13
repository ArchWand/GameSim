mod game;
mod player;

#[cfg(test)]
mod tests;

mod ui;
mod UI;

use game::MancalaState;
use game::Mancala;
use player::human::HumanPlayer;

use crate::game::Game;
use crate::game::PlayerTurn;
use crate::ui::App;


fn main() -> eframe::Result {
    println!("");
    println!("Start");

    eframe::run_native(
        "Shapes",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App { mancala: Mancala, state: MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 } }))),
    )
}
