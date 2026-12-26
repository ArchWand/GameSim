use std::fmt;
use eframe::wgpu::wgc::command::QueryError::Use;

use crate::magical;
use crate::magical::magicalgame::Athlete::Alchemist;
use crate::magical::magicalgame::Athlete::Gunk;
use crate::magical::magicalgame::Athlete::Legs;
use crate::magical::magicalgame::Athlete::NoPower;
use crate::magical::magicalgame::Athlete::RocketScientist;
use crate::magical::magicalgame::Phase::RolledDice;
use crate::magical::magicalgame::Phase::StartTurn;
use crate::mancala::game::PlayerTurn::{self, Player1, Player2};
use crate::magical::magicalgame::MagicalAction::*;
use crate::types::game::{Game, State};
use crate::types::player::Player;

#[derive(Clone, Copy)]
pub enum Phase {
    StartTurn,
    RolledDice
}

#[derive(Clone, Copy, PartialEq)]
pub enum Athlete {
    NoPower,
    Legs,
    Alchemist,
    Gunk,
    RocketScientist
}

#[derive(Clone, Copy)]
pub struct PlayerData {
    pub pos: u8,
    pub character: Athlete,
    pub is_tripped: bool
}

#[derive(Clone, Copy)]
pub struct MagicalState {  
    pub player_data: [PlayerData; 2],
    pub player_turn: PlayerTurn,
    pub turn_phase: Phase,
    pub rolled_num: Option<u8>
}

impl TryFrom<usize> for MagicalAction {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(Move(0)),
            1  => Ok(Move(1)),
            2  => Ok(Move(2)),
            3  => Ok(Move(3)),
            4  => Ok(Move(4)),
            5  => Ok(Move(5)),
            6  => Ok(Move(6)),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum MagicalAction {
    Roll,
    UseAbility,
    Move(u8),
    MoveRolled,
    StandUp,
}

impl MagicalState {
    fn marker(&self, spot: u8) -> char {
        let a = self.player_data[0].pos;
        let b = self.player_data[1].pos;
        match (a == spot, b == spot) {
            (true, true) => 'X', // both on this space
            (true, false) => 'A',
            (false, true) => 'B',
            (false, false) => '-',
        }
    }

    fn update_turn(&mut self) {
                match self.player_turn {
            Player1 => {
                self.player_turn = Player2;
            },
            Player2 => {
                self.player_turn = Player1;
            }
        }
        self.turn_phase = StartTurn;
    }

    fn main_move(&mut self, spaces: u8){
        self.player_data[self.player_turn as usize].pos += (spaces - self.gunk_minus());
    }

    fn gunk_minus(&self) -> u8 {
        if((self.player_data[self.player_turn as usize].character != Gunk) && (self.player_data[0].character == Gunk || self.player_data[1].character == Gunk)){
            1
        }else{
            0
        }
    }
}

impl State for MagicalState {
    type Action = MagicalAction;

    fn make_move(&mut self, action: MagicalAction){
        match action {
            Roll => {
                let roll: u8 = rand::random_range(1..=6);
                println!("You rolled {roll}.");
                self.rolled_num = Some(roll);
                self.turn_phase = RolledDice;
            },
            MoveRolled => {
                if let Some(spaces) = self.rolled_num {
                    self.main_move(spaces);
                }
                self.update_turn();
            }
            Move(spaces) => {
                self.main_move(spaces);
                self.update_turn();
            },
            StandUp => {
                self.player_data[self.player_turn as usize].is_tripped = false;
                self.update_turn();
            },
            UseAbility => {
                match self.player_data[self.player_turn as usize].character {
                    RocketScientist => {
                        if let Some(rn) = self.rolled_num {
                            self.player_data[self.player_turn as usize].is_tripped = true;
                            self.make_move(Move(rn * 2));
                        }
                    },
                    _ => {

                    }
                }
            }
            _ => {

            }
        }


        
    }

    fn is_valid_move(&self, action: <MagicalState as State>::Action) -> bool {
        true
    }

    fn valid_moves(&self) -> Vec<<MagicalState as State>::Action> {
        // match self.playerturn
        let player=self.player_data[self.player_turn as usize];
        match player.character {
            Legs => {
                match self.turn_phase {
                    StartTurn => {
                        if(player.is_tripped){
                            vec![StandUp]
                        }else{
                            vec![Roll, Move(5)]
                        }
                    },
                    RolledDice => {
                        vec![MoveRolled]
                    }
                }
            },
            Alchemist => {
                match self.turn_phase {
                    StartTurn => {
                        if(player.is_tripped){
                            vec![StandUp]
                        }else{
                            vec![Roll]
                        }
                    },
                    RolledDice => {
                        if let Some(rn) = self.rolled_num && rn <= 2 {
                            vec![MoveRolled, Move(4)]
                        }else{
                            vec![MoveRolled]
                        }
                    }
                }
            },
            RocketScientist => {
                match self.turn_phase {
                    StartTurn => {
                        if(player.is_tripped){
                            vec![StandUp]
                        }else{
                            vec![Roll]
                        }
                    },
                    RolledDice => {
                        vec![MoveRolled, UseAbility]
                    }
                }
            }
            _ => {
                match self.turn_phase {
                    StartTurn => {
                        if(player.is_tripped){
                            vec![StandUp]
                        }else{
                            vec![Roll]
                        }
                    },
                    RolledDice => {
                        vec![MoveRolled]
                    }
                }
            },
        }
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
            if self.state.player_turn == Player1 {
                //Apply move to board
                self.state.make_move(self.players[0].choose_move(&self.state).unwrap_or(Move(1)));
            } else {
                self.state.make_move(self.players[1].choose_move(&self.state).unwrap_or(Move(1)));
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
        write!(f, " Board [{:?},{:?}]\n", self.player_data[0].pos,self.player_data[1].pos)

    }
}