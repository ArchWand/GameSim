pub mod human;
pub mod random;

use crate::game::Game;

pub trait Player<G: Game> {
	fn id(&self) -> u8;
	fn choose_move(&self, state: &G::State) -> Option<G::Action>;
}
