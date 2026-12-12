use std::println;
use std::fmt;
use std::writeln;

use crate::player::Player;

pub trait Game {
    type State;
    // type Action;

    // fn moves(&self, s: MancalaState) -> MancalaState;
    fn default_board(&self) -> Self::State;

    // fn make_move(&self, state: Self::State) -> Self::State;
    // Make Moove 
    // Unmake Move

    fn run(&self);
}



// pub struct Action {
//     pub player: player
//     // pub move
// }

pub struct MancalaState {
    pub board: [u8; 14]
    // pub action: u8
}

impl fmt::Display for MancalaState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "  {:?}  ", &self.board[7..13]);
        writeln!(f, "{:?}                    {:?}  ", &self.board[13], &self.board[6]);
        writeln!(f, "  {:?}  ", &self.board[0..6])
    }
}

pub struct Mancala;

impl Game for Mancala {
    type State = MancalaState;    

    // fn moves(&self, s: MancalaState) -> MancalaState {
    //     todo!()
    // }

    // fn make_move(&self, state: MancalaState, action:   )

    fn default_board(&self) -> MancalaState {
        MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0] }
    }
    
    fn run(&self){
        todo!();
        //Loop
            //Take Player Whose Turn it is
            //Ask for Their Move
                //Match Player Type
                    // Human: Prompt Terminal
                    // AI: Run Expectimax
            //Apply move to board
    }
}

// pub fn main() {
//     println!("Hello, world!");

//     let game_state: MancalaState = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0] };

//     println!("{}", game_state);

//     // let arr = [10, 20, 30, 40, 50];
//     // let slice = &arr[1..4]; // elements at index 1, 2, 3
//     // slice = game_state::board[1..4];
//     // println!("{:?}", slice); // prints [20, 30, 40]
// }
