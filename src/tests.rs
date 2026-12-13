use crate::game::{PitChoice::{Pit0, Pit1, Pit2, Pit3, Pit4, Pit7, Pit8, Pit11}, PlayerTurn};

use super::*;

#[test]
fn move_from_pit1_1() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit1);
    assert_eq!(state.board, [4, 0, 5, 5, 5, 5, 0, 4, 4, 4, 4, 4, 4, 0]);
    assert_eq!(state.playerturn, PlayerTurn::Player2)
}

#[test]
fn move_from_pits_player_turn() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit2);
    assert_eq!(state.board, [4, 4, 0, 5, 5, 5, 1, 4, 4, 4, 4, 4, 4, 0]);
    assert_eq!(state.playerturn, PlayerTurn::Player1)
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

#[test]
fn move_from_pit1_4() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,15,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player2 };
    game.make_move(&mut state, Pit1);
    assert_eq!(state.board, [5, 1, 6, 6, 5, 5, 0, 5, 5, 5, 5, 5, 5, 1]);
}

#[test]
fn move_from_pit7_5() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,4,4,4,4,4,0,4,10,4,4,4,4,0], playerturn: PlayerTurn::Player2 };
    game.make_move(&mut state, Pit8);
    assert_eq!(state.board, [5, 5, 5, 5, 5, 4, 0, 4, 0, 5, 5, 5, 5, 1]);
}


#[test]
fn capture_test_1() {
    let game = Mancala;
    let mut state = MancalaState { board: [4,0,1,0,4,4, 0, 6,5,4,3,2,1, 0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit2);
    assert_eq!(state.board,                             [4,0,0,0,4,4, 5, 6,5,0,3,2,1 ,0]);
}

#[test]
fn capture_test_2() {
    let game = Mancala;
    let mut state = MancalaState { board: [2,0,0,0,4,4, 0, 6,5,4,3,2,1, 0], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit0);
    assert_eq!(state.board,                             [0,1,0,0,4,4, 4, 6,5,4,0,2,1 ,0]);
}

#[test]
fn capture_test_3() {
    let game = Mancala;
    let mut state = MancalaState { board: [2,0,5,9,4,4, 3, 2,0,0,3,2,1, 4], playerturn: PlayerTurn::Player2 };
    game.make_move(&mut state, Pit7);
    assert_eq!(state.board,                             [2,0,5,0,4,4, 3, 0,1,0,3,2,1, 14]);
}

// #[test]
// fn capture_test_4() {
//     let game = Mancala;
//     let mut state = MancalaState { board: [1,1,2,8,2,0, 10, 8,6,1,0,2,7, 0], playerturn: PlayerTurn::Player2 };
//     game.make_move(&mut state, Pit7);
//     assert_eq!(state.board,                             [1,1,2,8,2,0, 10, 8,6,1,0,2,7, 0]);
// }

#[test]
fn end_game_test_1() {
    let game = Mancala;
    let mut state = MancalaState { board: [0,0,0,1,0,0, 3, 2,2,0,3,2,1, 4], playerturn: PlayerTurn::Player1 };
    game.make_move(&mut state, Pit3);
    assert_eq!(state.board,                             [0,0,0,0,0,0, 6, 0,0,0,0,0,0, 12]);
}
