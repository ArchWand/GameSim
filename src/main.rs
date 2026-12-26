mod types;
mod mancala;

#[cfg(test)]
mod tests;
mod magical;

mod util;
mod ui;

use types::game::Game;
use mancala::game::{Mancala, MancalaState, PlayerTurn};
use mancala::player::*;
use ui::App;

use crate::magical::magicalgame::Athlete::{Alchemist, Gunk, Legs, NoPower, RocketScientist};
use crate::magical::magicalgame::Phase::StartTurn;
use crate::magical::magicalgame::PlayerData;
use crate::types::player::Player;
use crate::util::minimax::{StoreDiffAndWin, StoreDifference, SumSideAndStore};

use magical::magicalgame::{MagicalAthletes,MagicalState};

fn main()  {
    println!("");
    println!("Start");

    let ui_mode: bool = false;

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

    let mut athletes: MagicalAthletes = MagicalAthletes::new(
        MagicalState {
            player_data: [ 
                PlayerData {pos: 0, character: Legs             , is_tripped: false}, 
                PlayerData {pos: 0, character: RocketScientist  , is_tripped: false}],
            player_turn: PlayerTurn::Player1,
            turn_phase: StartTurn,
            rolled_num: None
        }, [
            Box::new(magical::player::HumanPlayer::new(0, "Player 1")),
            Box::new(magical::player::HumanPlayer::new(1, "Player 2")),
        ]
    );

    // let game: Box<dyn Game>; //Cant because of clone. Needs Dyn Clone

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

        // mancala.run();

        athletes.run();
    }
    
}
