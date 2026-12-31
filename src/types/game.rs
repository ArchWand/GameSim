use PlayerTurn::*;

pub trait Game: Sized {
    type State: State;

    fn run(&mut self, on_move: impl FnMut(&Self::State));
}

pub trait State: Clone {
    type Action;
    fn make_move(&mut self, action: Self::Action);
	fn undo_move(&mut self, _action: Self::Action) { unimplemented!(); }

    fn get_player_turn(&self) -> PlayerTurn;

    // Valid moves
    fn is_valid_move(&self, action: Self::Action) -> bool;
    fn valid_moves(&self) -> Vec<Self::Action>;
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum PlayerTurn {
    Player1,
    Player2
}

impl PlayerTurn {
    pub fn next_player(&self) -> Self {
        match self {
            Player1 => Player2,
            Player2 => Player1,
        }
    }
}

