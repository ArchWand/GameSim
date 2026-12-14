use core::clone::Clone;
use core::option::Option::None;

use crate::game::{State, mancala::{Mancala, MancalaState, PitChoice, PlayerTurn, PlayerTurn::*}};
use crate::player::Player;

pub struct MinimaxPlayer2;

impl Player<Mancala> for MinimaxPlayer2 {
	fn choose_move(&self, state: &MancalaState) -> Option<PitChoice> {
		let moves = state.valid_moves().into_iter();
		let score = |&action: &PitChoice| {
			let mut next = state.clone();
			next.make_move(action);
			minimax(&next, state.playerturn, 8)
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

fn minimax(state: &MancalaState, max_player: PlayerTurn, depth: u8) -> i32 {
	if depth == 0 {
		return eval_heuristic(&state, max_player);
	}

	let scores = state.valid_moves().into_iter().map(|action| {
		let mut next = state.clone();
		next.make_move(action);
		minimax(&next, max_player, depth - 1)
	});


    let best = if state.playerturn == max_player {
        scores.max()
    } else {
        scores.min()
    };

    best.unwrap_or_else(|| eval_heuristic(&state, max_player))
}

fn eval_heuristic(state: &MancalaState, max_player: PlayerTurn) -> i32 {
	if state.valid_moves().len() == 0 {
		return if max_player == Player1 && state.board[7] > state.board[13] ||
			max_player == Player2 && state.board[13] > state.board[7] {
				i32::MAX
		} else if max_player == Player1 && state.board[7] < state.board[13] ||
			max_player == Player2 && state.board[13] < state.board[7] {
				i32::MIN
		} else {
			0
		}
	}
	let sum_p1_side: u8 = state.board[0..6].into_iter().sum();
	let sum_p2_side: u8 = state.board[7..13].into_iter().sum();
	(sum_p1_side as i32 - sum_p2_side as i32) * (if max_player == Player1 { 1 } else { -1 }) + 2 * (state.board[7] as i32 - state.board[13] as i32) * (if max_player == Player1 { 1 } else { -1 })
}
