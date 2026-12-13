use core::clone::Clone;
use core::option::Option::None;

use crate::game::{Game, Mancala, PitChoice, PlayerTurn, State};
use crate::player::Player;

pub struct MinimaxPlayer;

fn find_best_move(game: &Mancala, alpha: PlayerTurn, depth: u8) -> (Option<PitChoice>, i32) {
	let mut best_move = None;
	let mut best_heuristic = if game.state.playerturn == alpha {
		i32::MIN
	} else {
		i32::MAX
	};

	if depth == 0 {
		return (best_move, best_heuristic)
	}

	let is_max = game.state.playerturn == alpha;
	for action in game.state.valid_moves() {
		let mut game_clone = game.clone();
		game_clone.make_move(action);
		let (curr_move, curr_heuristic) = find_best_move(&game_clone, alpha, depth - 1);
		if (curr_heuristic > best_heuristic) == is_max {
			// Technically swaps when heuristic is equal on min node. Could have performance impact?
			best_move = curr_move;
			best_heuristic = curr_heuristic;
		}
	}
	(best_move, best_heuristic)
}

impl Player<Mancala> for MinimaxPlayer {
	fn choose_move(&self, game: &Mancala) -> Option<PitChoice> {
		find_best_move(&game, game.state.playerturn, 7).0
	}
}
