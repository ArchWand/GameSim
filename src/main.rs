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
use crate::player::minimax::MinimaxPlayer;
use crate::player::random::RandomPlayer;
use crate::ui::App;


fn main()  {
    println!("");
    println!("Start");

    let ui_mode: bool = true;

    let default_pocket_count=4;
    let dpc = default_pocket_count;

    let mut mancala: Mancala = Mancala::new(
        MancalaState { 
            board: [dpc,dpc,dpc,dpc,dpc,dpc,0,dpc,dpc,dpc,dpc,dpc,dpc,0], 
            playerturn: PlayerTurn::Player1 
        }, [
            Box::new(HumanPlayer::new(0, "Player 1")),
            // Box::new(HumanPlayer::new(1, "Player 2")),
            Box::new(MinimaxPlayer),

    ]);

    // let mut mancala: Mancala = 
    // Mancala {
    //     state: MancalaState { 
    //         board: [dpc,dpc,dpc,dpc,dpc,dpc,0,dpc,dpc,dpc,dpc,dpc,dpc,0], 
    //         playerturn: PlayerTurn::Player1 
    //     }, 
    //     players: [
    //         Box::new(HumanPlayer::new(0, "Player 1")),
    //         Box::new(HumanPlayer::new(1, "Player 2")),
    //     ]
    // };

    if(ui_mode){
        match eframe::run_native(
            "Shapes",
            eframe::NativeOptions::default(),
            Box::new(|_cc| Ok(Box::new(App {mancala} ))),
        ) {
            Ok(_) => {},
            Err(_) => {println!("There was a rendering Error")}
        }
       
    }else{
        mancala.run();
    }
    
}
