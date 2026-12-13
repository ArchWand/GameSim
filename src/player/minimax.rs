use crate::game::{Game, Mancala, PitChoice};
use crate::player::Player;

pub struct MinimaxPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for MinimaxPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, game: &Mancala) -> Option<PitChoice> {
		todo!()
	}
}
