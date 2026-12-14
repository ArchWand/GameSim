use std::io;

use crate::game::{State, mancala::{Mancala, MancalaState, PitChoice}};
use crate::player::Player;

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
