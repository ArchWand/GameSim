use std::fmt;
use std::writeln;

use crate::types::game::{Game, State, PlayerTurn::*};
use crate::mancala::game::PitChoice::*;
use crate::types::{game::PlayerTurn, player::Player};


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

#[derive(Clone, Copy)]
pub struct MancalaState<const N: usize = 14> {
    pub board: [u8; N],
    pub playerturn: PlayerTurn
}

impl<const N: usize> MancalaState<N> {
    fn new(default_pit_count: u8, p1_store: usize, p2_store: usize) -> Self {
        let mut board = [default_pit_count; N];
        board[p1_store] = 0;
        board[p2_store] = 0;
        Self {
            board: board,
            playerturn: PlayerTurn::Player1
        }
    }
}

impl fmt::Display for MancalaState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "  ")?;
        for pit_index in (7..13).rev(){
             write!(f, " {:?} ", &self.board[pit_index])?;
        }
        writeln!(f, "")?;
        writeln!(f, "{:?}                    {:?}  ", &self.board[13], &self.board[6])?;
        writeln!(f, "  {:?}  ", &self.board[0..6])
    }
}

impl State for MancalaState {
    type Action = PitChoice; //This could be tuple of (Pitchoice, capture_decission: bool), which would be check if you capture.

    fn get_player_turn(&self) -> PlayerTurn {
        self.playerturn
    }

    fn make_move(&mut self, action: PitChoice) {
        let start_index= action as usize;
        let num_chips = self.board[start_index];

        //Pit and Store

        //Clear My Pit
        self.board[start_index] = 0 ;

        //Drop Em
        let mut pit_index = start_index;
        for _ in 1..(num_chips+1) as usize{
            pit_index = (pit_index + 1) % self.board.len();
            //Skip the Opponents Store
            if (self.playerturn == PlayerTurn::Player2 && pit_index == 6) ||
                (self.playerturn == PlayerTurn::Player1 && pit_index == 13) {
                pit_index = (pit_index + 1) % self.board.len();
            }
            self.board[pit_index] += 1;
        }
        
        //If you End on your side and the Opponents Blank, Capture
        if pit_index != 6 && pit_index != 13 {
            let opposite_pit_index = self.board.len() - 2 - pit_index;
            if self.board[pit_index] == 1 && self.board[opposite_pit_index] > 0 && Mancala::is_player_side(&self.playerturn, pit_index) && pit_index != Mancala::player_home_index(&self.playerturn) {
                let captured_total = 1 + self.board[opposite_pit_index];
                self.board[pit_index] = 0;
                self.board[opposite_pit_index] = 0;
                self.board[Mancala::state_home_index(&self)] += captured_total;
            } 
        }
        
        //Check if your side of the board is empty, and clear the side
        let sum_p1_side: u8 = self.board[0..6].iter().sum();
        let sum_p2_side: u8 = self.board[7..13].iter().sum();
        
        match self.playerturn {
            PlayerTurn::Player1 => {
                if sum_p1_side == 0 {
                    self.board[Mancala::player_home_index(&PlayerTurn::Player2)] += sum_p2_side;
                    for i in 7..13 as usize{
                        self.board[i] = 0;
                    }
                }
            },
            Player2 => {
                if sum_p2_side == 0 {
                    self.board[Mancala::player_home_index(&Player1)] += sum_p1_side;
                    for i in 0..6 as usize{
                        self.board[i] = 0;
                    }
                }
            }
        }

        //Turn update
        if Mancala::player_home_index(&self.playerturn) == pit_index {
            //Dont Turn Update
        }else{
            match self.playerturn {
                PlayerTurn::Player1 => {
                    self.playerturn = Player2;
                },
                PlayerTurn::Player2 => {
                    self.playerturn = Player1;
                }
            }
        }

    }

    fn is_valid_move(&self, pit: <MancalaState as State>::Action) -> bool {
        if self.board[pit as usize] == 0 {
            return false;
        }
        let i = pit as u8;
        if self.playerturn == PlayerTurn::Player1 {
            i < 6
        } else {
            i > 6
        }
    }

    fn valid_moves(&self) -> Vec<<MancalaState as State>::Action> {
        let pits = if self.playerturn == PlayerTurn::Player1 {
			[Pit0, Pit1, Pit2, Pit3, Pit4, Pit5]
		} else {
			[Pit7, Pit8, Pit9, Pit10, Pit11, Pit12]
		};

		return pits.into_iter().filter(|&p| self.is_valid_move(p)).collect();
    }
    
}

pub struct Mancala {
    pub(crate) state: MancalaState,
    pub players: [Box<dyn Player<Mancala>>; 2],
}

impl Mancala {
    // Warning: make_move, fmt::Display, and minimax heuristics do not respect generics
    const P1_STORE: usize = 6;
    const P2_STORE: usize = 13;

    pub fn new(players: [Box<dyn Player<Mancala>>; 2]) -> Self {
        Self {
            // 14 slots, 4 stones per pit
            state: MancalaState::<14>::new(4, Self::P1_STORE, Self::P2_STORE),
            players
        }
    }

    fn is_player_side(player: &PlayerTurn, pit_index: usize ) -> bool {
        (pit_index < 7) == matches!(player, PlayerTurn::Player1)
    }

    fn state_home_index(state: &MancalaState) -> usize {
        Mancala::player_home_index(&state.playerturn)
    }

    fn player_home_index(player: &PlayerTurn) -> usize {
        match player{
            PlayerTurn::Player1 => Self::P1_STORE,
            PlayerTurn::Player2 => Self::P2_STORE,
        }
    }
}

impl Game for Mancala {
    type State = MancalaState;

    fn run(&mut self, mut on_move: impl FnMut(&MancalaState)) -> (){
        //Loop
        loop {
            println!("{}", self.state);
            let player = &self.players[self.state.playerturn as usize];
            let Some(action) = player.choose_move(&self.state) else {
                break;
            };
            self.state.make_move(action);
            on_move(&self.state);
        }
    }
}
