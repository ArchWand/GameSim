use core::clone::Clone;
use core::option::Option::None;

use crate::lib::minimax::minimax;
use crate::game::{State, mancala::{Mancala, MancalaState, PitChoice}};
use crate::player::Player;

pub struct MinimaxPlayer;

impl Player<Mancala> for MinimaxPlayer {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let moves = state.valid_moves().into_iter();
		let score = |&action: &PitChoice| {
			let mut next = state.clone();
			next.make_move(action);
			minimax(&next, state.playerturn, 8)
		};

		let choice = moves.max_by_key(score);
		println!("minimax chose {}", match choice {
			Some(pit) => (pit as i32).to_string(),
			None => "None".to_string()
		});
		choice
	}
	fn is_interactive(&self) -> bool {
		false
	}
}
