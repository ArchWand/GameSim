use std::io;
use rand::seq::IndexedRandom;

use core::clone::Clone;
use core::marker::PhantomData;
use core::option::Option::None;

use crate::types::game::State;
use crate::mancala::game::{Mancala, MancalaState, PitChoice};
use crate::types::player::Player;
use crate::util::minimax::{Heuristic, minimax2};

pub struct HumanPlayer;

impl HumanPlayer {
	pub fn new(id: u8, name: &str) -> Self {
		Self { }
	}
}

impl Player<Mancala> for HumanPlayer {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let mut input = String::new();
		if state.valid_moves().is_empty() {
			return None;
		}
		loop {
			input.clear();
			println!("\nChoose a pit to move: ");
			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

			let Ok(pit) = input.trim().parse::<usize>() else {
				println!("Please enter a number.");
				continue;
			};

			let action = match PitChoice::try_from(pit) {
				Ok(action) if state.is_valid_move(action) => action,
				_ => {
					println!("{pit} is not a valid pit.");
					continue;
				}
			};

			return Some(action);
		}
	}
	
	fn is_interactive(&self) -> bool {
		true
	}
}

pub struct RandomPlayer;

impl Player<Mancala> for RandomPlayer {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		state.valid_moves().choose(&mut rand::rng()).copied()
	}
	fn is_interactive(&self) -> bool {
		false
	}
}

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
