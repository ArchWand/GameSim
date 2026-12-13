use rand::seq::IndexedRandom;

use crate::game::{Game, Mancala, PitChoice};
use crate::player::Player;

pub struct RandomPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for RandomPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, game: &Mancala) -> Option<PitChoice> {
		game.valid_moves(self).choose(&mut rand::rng()).copied()
	}
}
