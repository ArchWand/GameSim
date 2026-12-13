use rand::seq::IndexedRandom;

use crate::game::{Mancala, PitChoice, State};
use crate::player::Player;

pub struct RandomPlayer;

impl Player<Mancala> for RandomPlayer {
	fn choose_move(&self, game: &Mancala) -> Option<PitChoice> {
		game.state.valid_moves().choose(&mut rand::rng()).copied()
	}
}
