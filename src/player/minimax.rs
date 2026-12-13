use core::clone::Clone;
use core::option::Option::None;

use crate::game::{Mancala, MancalaState, PitChoice, PlayerTurn, PlayerTurn::*, State};
use crate::player::Player;

pub struct MinimaxPlayer;

impl Player<Mancala> for MinimaxPlayer {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		find_best_move(&state, state.playerturn, 7).0
	}
	fn is_interactive(&self) -> bool {
		false
	}
}

fn find_best_move(state: &MancalaState, alpha: PlayerTurn, depth: u8) -> (Option<PitChoice>, i32) {
	let mut best_move = None;
	let mut best_heuristic = if state.playerturn == alpha {
		i32::MIN
	} else {
		i32::MAX
	};

	if depth == 0 {
		return (best_move, eval_heuristic(&state, alpha))
	}

	let is_max = state.playerturn == alpha;
	for action in state.valid_moves() {
		let mut state_clone = state.clone();
		state_clone.make_move(action);
		let (curr_move, curr_heuristic) = find_best_move(&state_clone, alpha, depth - 1);
		if (curr_heuristic > best_heuristic) == is_max {
			// Technically swaps when heuristic is equal on min node. Could have performance impact?
			best_move = curr_move;
			best_heuristic = curr_heuristic;
		}
	}
	(best_move, best_heuristic)
}

fn eval_heuristic(state: &MancalaState, alpha: PlayerTurn) -> i32 {
	(state.board[7] as i32 - state.board[13] as i32) * (if alpha == Player1 { 1 } else { -1 })
}
