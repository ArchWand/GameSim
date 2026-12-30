use std::io;
use std::sync::mpsc::{self, Receiver, Sender};
use rand::seq::IndexedRandom;

use core::clone::Clone;
use core::marker::PhantomData;
use core::option::Option::None;

use crate::types::game::State;
use crate::types::player::Player;
use crate::quoridor::game::{Quoridor, QuoridorState, QuoridorMove};
use crate::util::minimax::{Heuristic, minimax2};

#[allow(dead_code)]
pub struct HumanPlayer {
	id: u8,
	name: String,
}

impl HumanPlayer {
	#[allow(dead_code)]
	pub fn new(id: u8, name: String) -> Self {
		Self { id, name }
	}
}

impl Player<Quoridor> for HumanPlayer {
	fn choose_move(&self, state: &QuoridorState) -> Option<QuoridorMove> {
		let mut input = String::new();
		if state.valid_moves().is_empty() {
			return None;
		}
		loop {
			input.clear();
			todo!("prompt the user correctly");
			println!("\nChoose a pit to move: ");
			match io::stdin().read_line(&mut input) {
				Ok(0) | Err(_) => return None,
				Ok(_) => {}
			}

			// let Ok(pit) = input.trim().parse::<usize>() else {
			// 	println!("Enter a number.");
			// 	continue;
			// };
			//
			// let action = match PitChoice::try_from(pit) {
			// 	Ok(action) if state.is_valid_move(action) => action,
			// 	_ => {
			// 		println!("Select a non-empty pit.");
			// 		continue;
			// 	}
			// };

			return None;
		}
	}
}

#[allow(dead_code)]
pub struct UiPlayer {
	sender: Sender<QuoridorMove>,
	moves: Receiver<QuoridorMove>,
}

impl UiPlayer {
	#[allow(dead_code)]
	pub fn new() -> Self {
		let (sender, moves) = mpsc::channel();
		Self { sender, moves }
	}
}
 
impl Player<Quoridor> for UiPlayer {
	fn choose_move(&self, state: &QuoridorState) -> Option<QuoridorMove> {
		if state.valid_moves().is_empty() {
			return None;
		};

		// Clear moves from before our turn
		while self.moves.try_recv().is_ok() {};

		loop {
			let Ok(action) = self.moves.recv() else {
				println!("UI pipe closed.");
				break None;
			};
			if state.is_valid_move(action) {
				break Some(action);
			}
			println!("Invalid move.");
		}
	}

	fn ui_sender(&self) -> Option<Sender<QuoridorMove>> {
		Some(self.sender.clone())
	}
}

#[allow(dead_code)]
pub struct RandomPlayer;

impl Player<Quoridor> for RandomPlayer {
	fn choose_move(&self, state: &QuoridorState) -> Option<QuoridorMove> {
		state.valid_moves().choose(&mut rand::rng()).copied()
	}
}

// #[allow(dead_code)]
// pub struct MinimaxPlayer<H> {
// 	heuristic: PhantomData<H>,
// }
//
// impl<H> MinimaxPlayer<H> {
// 	#[allow(dead_code)]
// 	pub fn new() -> Self {
// 		Self { heuristic: PhantomData }
// 	}
// }
//
// impl<H: Heuristic<QuoridorState> + Send> Player<Quoridor> for MinimaxPlayer<H> {
// 	fn choose_move(&self, state: &QuoridorState) -> Option<QuoridorMove> {
// 		let moves = state.valid_moves().into_iter();
// 		let score = |&action: &QuoridorMove| {
// 			let mut next = state.clone();
// 			next.make_move(action);
// 			minimax2::<H>(&next, state.playerturn, 7)
// 		};
//
// 		let choice = moves.max_by_key(score);
// 		println!("minimax chose {}", match choice {
// 			Some(pit) => (pit as i32).to_string(),
// 			None => "None".to_string()
// 		});
// 		choice
// 	}
// }
