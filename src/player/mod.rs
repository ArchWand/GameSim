pub mod human;
pub mod minimax;
pub mod random;

use crate::game::Game;

pub trait Player<G: Game> {
	fn id(&self) -> u8;
	fn choose_move(&self, game: &G) -> Option<G::Action>;
}
