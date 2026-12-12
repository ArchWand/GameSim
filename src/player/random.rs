use rand::seq::IndexedRandom;

use crate::game::{Mancala, MancalaState, PitChoice, PitChoice::*};
use crate::player::Player;

pub struct RandomPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for RandomPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let pits = if self.id() == 0 {
			[Pit0, Pit1, Pit2, Pit3, Pit4, Pit5]
		} else {
			[Pit7, Pit8, Pit9, Pit10, Pit11, Pit12]
		};

		let legal: Vec<PitChoice> = pits
			.into_iter()
			.filter(|&p| state.board[p as usize] != 0)
			.collect();

		legal.choose(&mut rand::rng()).copied()
	}
}
