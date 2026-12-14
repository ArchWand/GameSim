use crate::game::{State, mancala::{MancalaState, PitChoice, PlayerTurn, PlayerTurn::*}};

pub fn minimax(state: &MancalaState, max_player: PlayerTurn, depth: u8) -> i32 {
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

pub fn eval_heuristic(state: &MancalaState, max_player: PlayerTurn) -> i32 {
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
	(state.board[7] as i32 - state.board[13] as i32) * (if max_player == Player1 { 1 } else { -1 })
}
