use std::sync::mpsc::{self, Receiver, Sender};
use rand::seq::IndexedRandom;

use core::clone::Clone;
use core::marker::PhantomData;
use core::option::Option::None;

use crate::types::game::State;
use crate::types::player::Player;
use crate::quoridor::game::{Direction, Orientation, Position, Quoridor, QuoridorMove, QuoridorState};
use crate::util::{helper::read_value, minimax::{Heuristic, minimax2}};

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
		if state.valid_moves().is_empty() {
			return None;
		}

		enum MoveType {
			Pawn,
			Fence,
		}

		loop {
			let move_type = if !state.is_jump() {
				read_value::<MoveType>(
					"Move [p]awn or place [f]ence: ",
					"Enter 'p' or 'f'.",
					|s| match s.trim() {
						"p" => Some(MoveType::Pawn),
						"f" => Some(MoveType::Fence),
						_ => None,
					}
				)?
			} else {
				MoveType::Pawn
			};

			let action = match move_type {
				MoveType::Pawn => {
					let direction = read_value(
						"Select direction (wasd/UDLR/NESW): ",
						"Select direction (wasd/UDLR/NESW).",
						|s| match s.trim() {
							"w" | "U" | "N" => Some(Direction::Up),
							"s" | "D" | "E" => Some(Direction::Down),
							"a" | "L" | "S" => Some(Direction::Left),
							"d" | "R" | "W" => Some(Direction::Right),
							_ => None,
						}
					)?;
					QuoridorMove::MovePawn { direction }
				}
				MoveType::Fence => {
					let row = read_value( "Row:", "Enter row number (0-7).",
						|s| s.parse::<usize>().ok().filter(|&n| n < 8),
					)?;
					let col = read_value( "Col:", "Enter column number (0-7).",
						|s| s.parse::<usize>().ok().filter(|&n| n < 8),
					)?;
					let position = Position::new(row, col);

					let orientation = read_value(
						"[H]orizontal or [V]ertical?",
						"Select orientation (H or V).",
						|s| match s {
							"H" => Some(Orientation::Horizontal),
							"V" => Some(Orientation::Vertical),
							_ => None,
						},
					)?;

					QuoridorMove::PlaceFence {
						position,
						orientation,
					}
				}
			};

			if state.is_valid_move(action) {
				return Some(action);
			}

			println!("Invalid move.");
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

#[allow(dead_code)]
pub struct MinimaxPlayer<H> {
	heuristic: PhantomData<H>,
}

impl<H> MinimaxPlayer<H> {
	#[allow(dead_code)]
	pub fn new() -> Self {
		Self { heuristic: PhantomData }
	}
}

impl<H: Heuristic<QuoridorState> + Send> Player<Quoridor> for MinimaxPlayer<H> {
	fn choose_move(&self, state: &QuoridorState) -> Option<QuoridorMove> {
		let moves = state.valid_moves().into_iter();
		let score = |&action: &QuoridorMove| {
			let mut next = state.clone();
			next.make_move(action);
			minimax2::<QuoridorState, H>(&next, state.playerturn, 7)
		};

		let choice = moves.max_by_key(score);
		println!("minimax chose {}", choice.map(|m| m.to_string()).unwrap_or("None".to_string()));
		choice
	}
}
