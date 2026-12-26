use std::fmt;
use crate::mancala::game::PlayerTurn::{self, Player1, Player2};
use crate::magical::magicalgame::MagicalAction::*;
use crate::types::game::{Game, State};
use crate::types::player::Player;

#[derive(Clone, Copy)]
pub struct MagicalState {
    pub playerPositions: [u8; 2],
    pub playerturn: PlayerTurn
}

impl TryFrom<usize> for MagicalAction {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(Roll(0)),
            1  => Ok(Roll(1)),
            2  => Ok(Roll(2)),
            3  => Ok(Roll(3)),
            4  => Ok(Roll(4)),
            5  => Ok(Roll(5)),
            6  => Ok(Roll(6)),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy)]
pub enum MagicalAction {
    Roll(u8)
}

impl MagicalState {
    fn marker(&self, spot: u8) -> char {
        let [a, b] = self.playerPositions;
        match (a == spot, b == spot) {
            (true, true) => 'X', // both on this space
            (true, false) => 'A',
            (false, true) => 'B',
            (false, false) => '-',
        }
    }
}

impl State for MagicalState {
    type Action = MagicalAction;

    fn make_move(&mut self, action: MagicalAction){
        match action {
            Roll(spaces) => {
                self.playerPositions[self.playerturn as usize] += spaces;
            },
            _ => {

            }
        }


        //Turn update
        if false {
            //Dont Turn Update
        }else{
            match self.playerturn {
                Player1 => {
                    self.playerturn = Player2;
                },
                Player2 => {
                    self.playerturn = Player1;
                }
            }
        }
    }

    fn is_valid_move(&self, action: <MagicalState as State>::Action) -> bool {
        true
    }

    fn valid_moves(&self) -> Vec<<MagicalState as State>::Action> {
        vec![Roll(1), Roll(2), Roll(3), Roll(4), Roll(5), Roll(6)]
    }
    
}

pub struct MagicalAthletes {
    pub(crate) state: MagicalState,
    pub players: [Box<dyn Player<MagicalAthletes>>; 2],
    pub pending_game_state: Option<MagicalAction>
}


impl MagicalAthletes {

    pub fn new(state:MagicalState , players: [Box<dyn Player<MagicalAthletes>>; 2]) -> Self {
        Self { state, players, pending_game_state: None }
    }
}

impl Game for MagicalAthletes {
    type State = MagicalState;
    type Action = MagicalAction;

    fn run(&mut self) -> (){

        println!("{}", self.state);
        //Loop
        loop {
            //Take Player Whose Turn it is
            //Match Player Type
            if self.state.playerturn == Player1 {
                //Apply move to board
                self.state.make_move(self.players[0].choose_move(&self.state).unwrap_or(Roll(1)));
            } else {
                self.state.make_move(self.players[1].choose_move(&self.state).unwrap_or(Roll(1)));
            }

            println!("{}", self.state);
        }
    }

    fn schedule_make_move(&mut self, action: Self::Action) {
        // self.pending_game_state = Some(action);
    }
    
    fn execute_make_move(&mut self) {
        // if let Some(a) = self.pending_game_state { self.state.make_move(a);}
    }
    
    
}



impl fmt::Display for MagicalState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // write!(f, "  ")?;
        // for pit_index in (7..13).rev(){
        //      write!(f, " {:?} ", &self.board[pit_index])?;
        // }
        // writeln!(f, "")?;
        // writeln!(f, "{:?}                    {:?}  ", &self.board[13], &self.board[6])?;
        // writeln!(f, "  {:?}  ", &self.board[0..6])

        write!(f, "| START  {}  |", self.marker(0))?;
        for spot_index in (1..13){
            write!(f, " {} |", self.marker(spot_index))?;
        }
        writeln!(f, "")?;
        writeln!(f, "                                                        | {} |", self.marker(13))?;
        let end = 'E';
        writeln!(f, "| {} |                                                   | {} |", end, self.marker(14))?;
        write!(f, "|")?;
        for spot_index in (15..30).rev(){
            write!(f, " {} |", self.marker(spot_index))?;
        }
        writeln!(f, "")?;
        write!(f, " Board {:?}", self.playerPositions)

    }
}