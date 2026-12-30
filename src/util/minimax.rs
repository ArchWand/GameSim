use core::iter::{IntoIterator, Iterator};

use crate::types::game::{State, PlayerTurn, PlayerTurn::*};
use crate::mancala::game::MancalaState;

pub trait Heuristic<S: State> {
    fn eval_heuristic(state: &S, me: PlayerTurn) -> i32;
}

/// Minimax on 2-player zero-sum games
pub fn minimax2<S, H>(state: &S, me: PlayerTurn, depth: u8) -> i32 where
    S: State,
	H: Heuristic<S>,
{
    minimax2helper::<S, H>(state, me, depth, -i32::MAX, i32::MAX)
}

pub fn minimax2helper<S, H>(state: &S, me: PlayerTurn, depth: u8, mut alpha: i32, mut beta: i32) -> i32 where
    S: State,
	H: Heuristic<S>,
{
	if depth == 0 {
		return H::eval_heuristic(state, me);
	}

    let moves = state.valid_moves();
    if moves.is_empty() {
		return H::eval_heuristic(state, me);
    }

    let maximizing = state.get_player_turn() == me;
    let mut best = if maximizing { i32::MIN } else { i32::MAX };

    for action in moves {
		let mut next = state.clone();
		next.make_move(action);
		let score = minimax2helper::<S, H>(&next, me, depth - 1, alpha, beta);

        if maximizing {
            best = best.max(score);
            alpha = alpha.max(best);
        } else {
            best = best.min(score);
            beta = beta.min(best);
        }

        if alpha >= beta {
            break;
        }
    }

    best
}

#[allow(dead_code)]
pub struct StoreDifference;
impl Heuristic<MancalaState> for StoreDifference {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        let diff = state.board[6] as i32 - state.board[13] as i32;
        if me == Player1 { diff } else { -diff }
    }
}

#[allow(dead_code)]
pub struct StoreDiffAndWin;
impl Heuristic<MancalaState> for StoreDiffAndWin {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        if state.valid_moves().len() == 0 {
            return if me == Player1 && state.board[6] > state.board[13] ||
                me == Player2 && state.board[13] > state.board[6] {
                    i32::MAX
            } else if me == Player1 && state.board[6] < state.board[13] ||
                me == Player2 && state.board[13] < state.board[6] {
                    i32::MIN
            } else {
                0
            }
        }
        let diff = state.board[6] as i32 - state.board[13] as i32;
        if me == Player1 { diff } else { -diff }
    }
}

#[allow(dead_code)]
pub struct SumSideAndStore;
impl Heuristic<MancalaState> for SumSideAndStore {
    fn eval_heuristic(state: &MancalaState, me: PlayerTurn) -> i32 {
        if state.valid_moves().len() == 0 {
            return if me == Player1 && state.board[6] > state.board[13] ||
                me == Player2 && state.board[13] > state.board[6] {
                    i32::MAX
            } else if me == Player1 && state.board[6] < state.board[13] ||
                me == Player2 && state.board[13] < state.board[6] {
                    i32::MIN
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
