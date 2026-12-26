use std::io;

use crate::{magical::magicalgame::{MagicalAction::{self, Move, Roll}, MagicalAthletes, MagicalState}, types::{game::State, player::Player}};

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

            let valid_moves = state.valid_moves();
            if valid_moves.len() == 1 { 
                return Some(valid_moves[0]);
            }; 

			println!("Choose a Action: ");

            for move_index in 0..valid_moves.len() {
                let choice: MagicalAction = valid_moves[move_index];
                let choice_num: usize = move_index + 1;
                println!("[{choice_num}]: {choice:?}");
            }

			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

            let Ok(chosen_move_index) = input.trim().parse::<usize>() else {
				println!("Please enter a number.");
				continue;
			};

            if (chosen_move_index == 0 || chosen_move_index > valid_moves.len()){
                println!("Please enter a valid number.");
				continue;
            }

			return Some(valid_moves[chosen_move_index-1]);

			// let action = match MagicalAction::try_from(rollNum) {
			// 	Ok(action) if state.is_valid_move(action) => action,
			// 	_ => {
			// 		println!("{rollNum} is not a valid roll.");
			// 		continue;
			// 	}
			// };

		}

	}
	
	fn is_interactive(&self) -> bool {
		true
	}
}
