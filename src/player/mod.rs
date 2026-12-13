pub mod human;
pub mod minimax;
pub mod minimax2;
pub mod random;

use crate::game::{Game, State};

pub trait Player<G: Game> {
	fn choose_move(&self, state: &G::State) -> Option<<G::State as State>::Action>;
	fn is_interactive(&self) -> bool;
}
