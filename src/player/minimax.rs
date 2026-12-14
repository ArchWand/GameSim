use core::clone::Clone;
use core::marker::PhantomData;
use core::option::Option::None;

use crate::util::minimax::{Heuristic, minimax2};
use crate::game::{State, mancala::{Mancala, MancalaState, PitChoice}};
use crate::player::Player;

pub struct MinimaxPlayer<H> {
	heuristic: PhantomData<H>,
}

impl<H> MinimaxPlayer<H> {
	pub fn new() -> Self {
		Self { heuristic: PhantomData }
	}
}

impl<H: Heuristic<MancalaState>> Player<Mancala> for MinimaxPlayer<H> {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let moves = state.valid_moves().into_iter();
		let score = |&action: &PitChoice| {
			let mut next = state.clone();
			next.make_move(action);
			minimax2::<H>(&next, state.playerturn, 7)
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
