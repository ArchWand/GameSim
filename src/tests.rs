use crate::game::{PitChoice::Pit1, PlayerTurn};

use super::*;

#[test]
fn move_from_pit1_1() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit1);
    assert_eq!(state.board, [4, 0, 5, 5, 5, 5, 0, 4, 4, 4, 4, 4, 4, 0]);
}

#[test]
fn move_from_pit1_2() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,10,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit1);
    assert_eq!(state.board, [4, 0, 5, 5, 5, 5, 1, 5, 5, 5, 5, 5, 4, 0]);
}

#[test]
fn move_from_pit1_3() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,15,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit1);
    assert_eq!(state.board, [5, 1, 6, 6, 5, 5, 1, 5, 5, 5, 5, 5, 5, 0]);
}