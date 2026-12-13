use std::println;
use std::fmt;
use std::writeln;

use crate::game::PitChoice::*;
use crate::game::PlayerTurn::*;
use crate::player::Player;

pub trait State<G: Game> {
    // Valid moves
    fn is_valid_move(&self, action: G::Action) -> bool;
    fn valid_moves(&self) -> Vec<G::Action>;
}

pub trait Game: Sized {
    type State;
    type Action;

    fn get_state(&self) -> Self::State;
    fn default_state(&self) -> Self::State;

    // Make Moove 
    fn make_move(&mut self, action: Self::Action);

    fn run(&mut self);
}

#[derive(Clone, Copy)]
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

impl TryFrom<usize> for PitChoice {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(Pit0),
            1  => Ok(Pit1),
            2  => Ok(Pit2),
            3  => Ok(Pit3),
            4  => Ok(Pit4),
            5  => Ok(Pit5),
            7  => Ok(Pit7),
            8  => Ok(Pit8),
            9  => Ok(Pit9),
            10 => Ok(Pit10),
            11 => Ok(Pit11),
            12 => Ok(Pit12),
            _ => Err(()),
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum PlayerTurn {
    Player1,
    Player2
}

#[derive(Clone, Copy)]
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

impl State<Mancala> for MancalaState {
    fn is_valid_move(&self, action: <Mancala as Game>::Action) -> bool {
        let i = action as u8;
        if self.playerturn == Player1 {
            i < 6
        } else {
            i > 6
        }
    }

    fn valid_moves(&self) -> Vec<<Mancala as Game>::Action> {
        let pits = if self.playerturn == Player1 {
			[Pit0, Pit1, Pit2, Pit3, Pit4, Pit5]
		} else {
			[Pit7, Pit8, Pit9, Pit10, Pit11, Pit12]
		};

		return pits.into_iter().filter(|&p| self.board[p as usize] != 0).collect();
    }
}

pub struct Mancala {
    pub(crate) state: MancalaState,
    pub players: [Box<dyn Player<Mancala>>; 2]
}

impl Mancala {
    const num_pits: usize = 12; 
    const num_stores: usize = 2; 
    const num_pits_and_stores: usize = Mancala::num_pits + Mancala::num_stores ; 

    pub fn new(state: MancalaState, players: [Box<dyn Player<Mancala>>; 2]) -> Self {
        Self { state, players }
    }

    fn is_player_side(player: &PlayerTurn, pit_index: usize ) -> bool {
        if(pit_index < 7){
            match player {
                Player1 => true,
                Player2 => false
            }
        }else{
            match player {
                Player1 => false,
                Player2 => true
            }
        }
    }

    fn state_home_index(state: &mut MancalaState) -> usize {
        Mancala::player_home_index(&state.playerturn)
    }

    fn player_home_index(player: &PlayerTurn) -> usize {
        match player{
            Player1 => 6,
            Player2 => 13
        }
    }

    // fn add_stone_to_space(&mut self, pit_index: u8) {
    //     self::MancalaState.board[pit_index] += 1;
    // }
}

impl Game for Mancala {
    type State = MancalaState;
    type Action = PitChoice; //This could be tuple of (Pitchoice, capture_decission: bool), which would be check if you capture.

    fn get_state(&self) -> Self::State {
        self.state
    }

    fn default_state(&self) -> MancalaState {
        MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 }
    }

    // fn make_move(&self, state: &mut MancalaState, action: PitChoice){
    fn make_move(&mut self, action: PitChoice){
        let start_index= action as usize;
        let num_chips = self.state.board[start_index];

        //Pit and Store

        //Clear My Pit
        self.state.board[start_index] = 0 ;

        //Drop Em
        let mut pit_index = start_index;
        for i in 1..(num_chips+1) as usize{
            pit_index = (pit_index + 1) % Mancala::num_pits_and_stores;
            //Skip the Opponents Store
            if(self.state.playerturn == Player2 && pit_index == 6 ||
                self.state.playerturn == Player1 && pit_index == 13){
                pit_index = (pit_index + 1) % Mancala::num_pits_and_stores;
            }
            self.state.board[pit_index] += 1;
        }
        
        //If you End on your side and the Opponents Blank, Capture
        if(pit_index != 6 && pit_index != 13){
            let opposite_pit_index = Mancala::num_pits - pit_index;
            if(self.state.board[pit_index] == 1 && self.state.board[opposite_pit_index] > 0 && Mancala::is_player_side(&self.state.playerturn, pit_index) && pit_index != Mancala::player_home_index(&self.state.playerturn) ) {
                let captured_total = 1 + self.state.board[opposite_pit_index];
                self.state.board[pit_index] = 0;
                self.state.board[opposite_pit_index] = 0;
                self.state.board[Mancala::state_home_index(&mut self.state)] += captured_total;
            } 
        }
        
        //Check if your side of the board is empty, and clear the side
        let sum_p1_side: u8 = self.state.board[0..6].iter().sum();
        let sum_p2_side: u8 = self.state.board[7..13].iter().sum();
        
        match self.state.playerturn {
            Player1 => {
                if(sum_p1_side == 0){
                    self.state.board[Mancala::player_home_index(&Player2)] += sum_p2_side;
                    for i in 7..13 as usize{
                        self.state.board[i] = 0;
                    }
                }
            },
            Player2 => {
                if(sum_p2_side == 0){
                    self.state.board[Mancala::player_home_index(&Player1)] += sum_p1_side;
                    for i in 0..6 as usize{
                        self.state.board[i] = 0;
                    }
                }
            }
        }

        //Turn update
        if(Mancala::player_home_index(&self.state.playerturn) == pit_index){
            //Dont Turn Update
            println!("{pit_index} is your home! Play again.");
        }else{
            match self.state.playerturn {
                Player1 => {
                    self.state.playerturn = Player2;
                },
                Player2 => {
                    self.state.playerturn = Player1;
                }
            }
        }

    }

    fn run(&mut self) -> (){

        println!("{}", self.state);
        //Loop
        loop {
            //Take Player Whose Turn it is
            //Match Player Type
            if(self.state.playerturn == Player1){
                //Apply move to board
                // self.make_move( Pit1);
                self.make_move(self.players[0].choose_move(self).unwrap_or(Pit0));
            } else {
                self.make_move(self.players[1].choose_move(self).unwrap_or(Pit7));
                // self.make_move( Pit1);
            }

            println!("{}", self.state);
        }
    }
}
