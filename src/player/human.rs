use std::io;

use crate::game::{Mancala, MancalaState, PitChoice};
use crate::player::Player;

pub struct HumanPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for HumanPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let mut input = String::new();
		loop {
			input.clear();
			println!("{}\nChoose a pit to move: ", state);
			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

			let Ok(pit) = input.trim().parse::<usize>() else {
				println!("Please enter a number.");
				continue;
			};

			match PitChoice::try_from(pit) {
				Ok(choice) => return Some(choice),
				Err(_) => println!("{pit} is not a valid pit."),
			}
		}
	}
}
