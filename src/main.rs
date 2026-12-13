mod game;
mod player;

#[cfg(test)]
mod tests;

mod ui;

use std::fmt::Error;

use game::MancalaState;
use game::Mancala;
use player::human::HumanPlayer;

use crate::game::Game;
use crate::game::PlayerTurn;
use crate::ui::App;


fn main() -> Result<eframe::Result, Error> {
    println!("");
    println!("Start");

    let ui_mode: bool = true;

    let default_pocket_count=4;
    let dpc = default_pocket_count;

    // if(ui_mode){
        Ok(eframe::run_native(
            "Shapes",
            eframe::NativeOptions::default(),
            Box::new(|_cc| Ok(Box::new(App { mancala: Mancala { state: MancalaState { board: [dpc,dpc,dpc,dpc,dpc,dpc,0,dpc,dpc,dpc,dpc,dpc,dpc,0], playerturn: PlayerTurn::Player1 } } } ))),
        ))
    // }else{
    //     { Mancala::run() }
    // }
    
}
