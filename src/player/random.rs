use rand::seq::IndexedRandom;

use crate::game::{State, mancala::{Mancala, MancalaState, PitChoice}};
use crate::player::Player;

pub struct RandomPlayer;

impl Player<Mancala> for RandomPlayer {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		state.valid_moves().choose(&mut rand::rng()).copied()
	}
	fn is_interactive(&self) -> bool {
		false
	}
}
