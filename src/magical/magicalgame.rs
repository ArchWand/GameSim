use std::fmt;
use crate::mancala::game::PlayerTurn;
use crate::magical::magicalgame::MagicalAction::*;
use crate::types::game::{Game, State};
use crate::types::player::Player;

#[derive(Clone, Copy)]
pub struct MagicalState {
    pub playerPositions: [u8; 2],
    pub playerturn: PlayerTurn
}

#[derive(Clone, Copy)]
pub enum MagicalAction {
    Roll(u8)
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
        // //Loop
        // loop {
        //     //Take Player Whose Turn it is
        //     //Match Player Type
        //     if self.state.playerturn == Player1 {
        //         //Apply move to board
        //         self.state.make_move(self.players[0].choose_move(&self.state).unwrap_or(Pit0));
        //     } else {
        //         self.state.make_move(self.players[1].choose_move(&self.state).unwrap_or(Pit7));
        //     }

        //     println!("{}", self.state);
        // }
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
        
        let mut playername: char;

        playername = match (self.playerPositions[0] == 0, self.playerPositions[1] == 0) {(true, true) => 'X', (true, false) => 'A',(false, true) => 'B',(false, false) => '-',};

        write!(f, "| START  {}  |", playername)?;
        for spot_index in (1..13){
            playername = '-';
            if(self.playerPositions[0] == spot_index){
                playername = 'A';
            }
            if(self.playerPositions[1] == spot_index){
                playername = 'B';
            }
            write!(f, " {} |", playername)?;
        }
        writeln!(f, "")?;
        playername = match (self.playerPositions[0] == 13, self.playerPositions[1] == 13) {(true, true) => 'X', (true, false) => 'A',(false, true) => 'B',(false, false) => '-',};
        writeln!(f, "                                                        | {} |", playername)?;
        let end = 'E';
        playername = match (self.playerPositions[0] == 14, self.playerPositions[1] == 14) {(true, true) => 'X', (true, false) => 'A',(false, true) => 'B',(false, false) => '-',};
        writeln!(f, "| {} |                                                   | {} |", end, playername)?;
        write!(f, "|")?;
        for spot_index in (15..30).rev(){
            playername = '-';
            if(self.playerPositions[0] == spot_index){
                playername = 'A';
            }
            if(self.playerPositions[1] == spot_index){
                playername = 'B';
            }
            write!(f, " {} |", playername)?;
        }
        writeln!(f, "")?;
        write!(f, " Board {:?}", self.playerPositions)

    }
}