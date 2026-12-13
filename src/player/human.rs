use std::io;

use crate::game::{Game, Mancala, PitChoice};
use crate::player::Player;

pub struct HumanPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for HumanPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, game: &Mancala) -> Option<PitChoice> {
		let mut input = String::new();
		if game.valid_moves(self).is_empty() {
			return None;
		}
		loop {
			input.clear();
			println!("{}\nChoose a pit to move: ", game.default_state());
			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

			let Ok(pit) = input.trim().parse::<usize>() else {
				println!("Please enter a number.");
				continue;
			};

			let action = match PitChoice::try_from(pit) {
				Ok(action) if game.is_valid_move(self, action) => action,
				_ => {
					println!("{pit} is not a valid pit.");
					continue;
				}
			};

			return Some(action);
		}
	}
}
