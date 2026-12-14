mod game;
mod player;

#[cfg(test)]
mod tests;

mod util;
mod ui;

use game::{Game, mancala::{Mancala, MancalaState, PlayerTurn}};
use player::human::HumanPlayer;
use player::minimax::MinimaxPlayer;
use player::random::RandomPlayer;
use ui::App;

use crate::util::minimax::{StoreDiffAndWin, StoreDifference, SumSideAndStore};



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
            // Box::new(RandomPlayer),
            Box::new(MinimaxPlayer::<StoreDiffAndWin>::new()),
            // Box::new(MinimaxPlayer::<SumSideAndStore>::new()),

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

    if ui_mode {
        match eframe::run_native(
            "Shapes",
            eframe::NativeOptions::default(),
            Box::new(|_cc| Ok(Box::new(App {mancala, move_at: None } ))),
        ) {
            Ok(_) => {},
            Err(_) => {println!("There was a rendering Error")}
        }
       
    }else{
        mancala.run();
    }
    
}
