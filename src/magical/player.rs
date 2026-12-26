use std::io;

use crate::{magical::magicalgame::{MagicalAction::{self, Roll}, MagicalAthletes, MagicalState}, types::{game::State, player::Player}};

pub struct HumanPlayer;

impl HumanPlayer {
	pub fn new(id: u8, name: &str) -> Self {
		Self { }
	}
}

impl Player<MagicalAthletes> for HumanPlayer {
	fn choose_move(&self, state: &MagicalState) -> Option<MagicalAction> {
        let mut input = String::new();
		if state.valid_moves().is_empty() {
			return None;
		}
        
		loop {
			input.clear();
			println!("\nChoose a Roll: ");
			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

			let Ok(rollNum) = input.trim().parse::<usize>() else {
                let roll: u8 = rand::random_range(1..=6);
                println!("You rolled {roll}.");
                return Some(Roll(roll));
				// println!("Please enter a number.");
				// continue;
			};

			let action = match MagicalAction::try_from(rollNum) {
				Ok(action) if state.is_valid_move(action) => action,
				_ => {
					println!("{rollNum} is not a valid roll.");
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
