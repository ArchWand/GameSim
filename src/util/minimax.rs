use core::iter::{IntoIterator, Iterator};

use crate::types::game::State;
use crate::mancala::game::{MancalaState, PlayerTurn, PlayerTurn::*};

pub trait Heuristic<S: State> {
    fn eval_heuristic(state: &S, me: PlayerTurn) -> i32;
}

/// Minimax on 2-player zero-sum games
pub fn minimax2<H>(state: &MancalaState, me: PlayerTurn, depth: u8) -> i32 where
	H: Heuristic<MancalaState>,
{
	if depth == 0 {
		return H::eval_heuristic(&state, me);
	}

	let scores = state.valid_moves().into_iter().map(|action| {
		let mut next = state.clone();
		next.make_move(action);
		minimax2::<H>(&next, me, depth - 1)
	});


    let best = if state.playerturn == me {
        scores.max()
    } else {
        scores.min()
    };

    best.unwrap_or_else(|| H::eval_heuristic(&state, me))
}

pub struct StoreDifference;
impl Heuristic<MancalaState> for StoreDifference {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        let diff = state.board[6] as i32 - state.board[13] as i32;
        if me == Player1 { diff } else { -diff }
    }
}

pub struct StoreDiffAndWin;
impl Heuristic<MancalaState> for StoreDiffAndWin {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        if state.valid_moves().len() == 0 {
            return if me == Player1 && state.board[6] > state.board[13] ||
                me == Player2 && state.board[13] > state.board[6] {
                    i32::MAX
            } else if me == Player1 && state.board[6] < state.board[13] ||
                me == Player2 && state.board[13] < state.board[6] {
                    -i32::MAX
            } else {
                0
            }
        }
        let diff = state.board[6] as i32 - state.board[13] as i32;
        if me == Player1 { diff } else { -diff }
    }
}

pub struct SumSideAndStore;
impl Heuristic<MancalaState> for SumSideAndStore {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        if state.valid_moves().len() == 0 {
            return if me == Player1 && state.board[6] > state.board[13] ||
                me == Player2 && state.board[13] > state.board[6] {
                    i32::MAX
            } else if me == Player1 && state.board[6] < state.board[13] ||
                me == Player2 && state.board[13] < state.board[6] {
                    -i32::MAX
            } else {
                0
            }
        }
        let sum_p1_side: u8 = state.board[0..6].into_iter().sum();
        let sum_p2_side: u8 = state.board[7..13].into_iter().sum();
        let sum_diff = sum_p1_side as i32 - sum_p2_side as i32;
        let store_diff = state.board[6] as i32 - state.board[13] as i32;
        let diff = sum_diff + store_diff;
        if me == Player1 { diff } else { -diff }
    }
}
