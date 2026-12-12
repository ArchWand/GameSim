use crate::game::{Game};

pub trait Player<T: Game> {
	fn id(&self) -> u8;
	fn choose_move(&self, state: &T::State) -> T::Action;
}

