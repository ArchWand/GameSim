pub mod human;
pub mod minimax;
pub mod random;

use crate::game::Game;

pub trait Player<G: Game> {
	fn choose_move(&self, game: &G) -> Option<G::Action>;
}
