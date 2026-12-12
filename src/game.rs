use std::println;
use std::fmt;
use std::writeln;

use crate::game::PitChoice::Pit1;
use crate::game::PitChoice::Pit2;
use crate::game::PitChoice::Pit3;
use crate::game::PlayerTurn::Player1;
use crate::game::PlayerTurn::Player2;
use crate::player::Player;

pub trait Game {
    type State;
    type Action;

    fn default_state(&self) -> Self::State;

    // Make Moove 
    fn make_move(&self, state: &mut Self::State, action: Self::Action);
    
    // Unmake Move
    fn unmake_move(&self, state: Self::State, action: Self::Action);

    //IsValidMove

    fn run(&self);
}



pub trait Action {
    // pub player: player
    // pub move
    // type Moves;
}

// pub struct MancalaAction;

// impl Action for MancalaAction{
//     type Moves = Vec<PitChoice>;
// }

pub enum PitChoice {
    Pit0 = 0,
    Pit1,
    Pit2,
    Pit3,
    Pit4,
    Pit5,
    // Home0, 
    Pit7 = 7,
    Pit8,
    Pit9,
    Pit10,
    Pit11,
    Pit12,
    // Home1,
}

#[derive(PartialEq)]
pub enum PlayerTurn {
    Player1,
    Player2
}
pub struct MancalaState {
    pub board: [u8; 14],
    pub playerturn: PlayerTurn
    // pub action: u8
}

impl fmt::Display for MancalaState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "  ");
        for pit_index in (7..13).rev(){
             write!(f, " {:?} ", &self.board[pit_index]);
        }
        writeln!(f, "");
        writeln!(f, "{:?}                    {:?}  ", &self.board[13], &self.board[6]);
        writeln!(f, "  {:?}  ", &self.board[0..6])
    }
}

pub struct Mancala;

impl Mancala {
    const num_pits_and_stores: usize = 14; 

    // fn add_stone_to_space(&mut self, pit_index: u8) {
    //     self::MancalaState.board[pit_index] += 1;
    // }
}

impl Game for Mancala {
    type State = MancalaState;
    type Action = PitChoice;

    fn default_state(&self) -> MancalaState {
        MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 }
    }

    fn make_move(&self, state: &mut MancalaState, action: PitChoice){
        let start_index= action as usize;
        let num_chips = state.board[start_index];

        //Pit and Store

        //Clear My Pit
        state.board[start_index] = 0 ;

        //Drop Em
        let mut pit_index = start_index;
        for i in 1..(num_chips+1) as usize{
            pit_index = (pit_index + 1) % Mancala::num_pits_and_stores;
            //Skip the Opponents Store
            if( state.playerturn == Player2 && pit_index == 6 ||
                state.playerturn == Player1 && pit_index == 13){
                pit_index += 1;
            }
            state.board[pit_index % Mancala::num_pits_and_stores] += 1;
        }
        
        //If you End on your side and the Opponents Blank, Capture

        //Check if your side of the board is empty, and clear the side
    }


    fn unmake_move(&self, state: MancalaState, action: PitChoice) {
        todo!();
    }
    
    fn run(&self){
        let mut state: MancalaState = self.default_state();
        self.make_move(&mut state, Pit1);
        // self.make_move(&mut state, Pit3);

        println!("{}", state);
        
        //Loop
            //Take Player Whose Turn it is
            //Ask for Their Move
                //Match Player Type
                    // Human: Prompt Terminal
                    // AI: Run Expectimax
            //Apply move to board
    }
}