pub trait State {
    type Action;
    fn make_move(&mut self, action: Self::Action);

    // Valid moves
    fn is_valid_move(&self, action: Self::Action) -> bool;
    fn valid_moves(&self) -> Vec<Self::Action>;
}

pub trait Game: Sized {
    type State: State;

    fn run(&mut self, on_move: impl FnMut(&Self::State));
}
