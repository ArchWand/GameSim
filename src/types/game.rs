// use crate::mancala::game::PlayerTurn;

// enum NodeKind { Max, Min, Chance, Terminal }

pub trait State {
    type Action;
    fn make_move(&mut self, action: Self::Action);

    // Valid moves
    fn is_valid_move(&self, action: Self::Action) -> bool;
    fn valid_moves(&self) -> Vec<Self::Action>;

    // fn kind(&self, max_player: PlayerTurn) -> NodeKind;
}

pub trait Game: Sized {
    type State: State;
    type Action;

    fn run(&mut self);

    fn schedule_make_move(&mut self, action: Self::Action);
    fn execute_make_move(&mut self);
}
