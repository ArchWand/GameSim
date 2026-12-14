use crate::types::game::State;
use crate::mancala::game::{PitChoice::*, PlayerTurn};

use super::*;

// use Mancala

#[test]
fn move_from_pit1_1() {
    let mut game = Mancala::new( 
        MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 },
        [
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
        ]);
    game.state.make_move(Pit1);
    assert_eq!(game.state.board, [4, 0, 5, 5, 5, 5, 0, 4, 4, 4, 4, 4, 4, 0]);
    assert_eq!(game.state.playerturn, PlayerTurn::Player2)
}

#[test]
fn move_from_pits_player_turn() {
    let mut game = Mancala::new(MancalaState { board: [4,4,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 }, [
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]) ;
    game.state.make_move(Pit2);
    assert_eq!(game.state.board, [4, 4, 0, 5, 5, 5, 1, 4, 4, 4, 4, 4, 4, 0]);
    assert_eq!(game.state.playerturn, PlayerTurn::Player1)
}

#[test]
fn move_from_pit1_2() {
    let mut game = Mancala::new(MancalaState { board: [4,10,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 }, [
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit1);
    assert_eq!(game.state.board, [4, 0, 5, 5, 5, 5, 1, 5, 5, 5, 5, 5, 4, 0]);
}

#[test]
fn move_from_pit1_3() {
    let mut game = Mancala::new( MancalaState { board: [4,15,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player1 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit1);
    assert_eq!(game.state.board, [5, 1, 6, 6, 5, 5, 1, 5, 5, 5, 5, 5, 5, 0]);
}

#[test]
fn move_from_pit1_4() {
    let mut game = Mancala::new(MancalaState { board: [4,15,4,4,4,4,0,4,4,4,4,4,4,0], playerturn: PlayerTurn::Player2 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit1);
    assert_eq!(game.state.board, [5, 1, 6, 6, 5, 5, 0, 5, 5, 5, 5, 5, 5, 1]);
}

#[test]
fn move_from_pit7_5() {
    let mut game = Mancala::new(MancalaState { board: [4,4,4,4,4,4,0,4,10,4,4,4,4,0], playerturn: PlayerTurn::Player2 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit8);
    assert_eq!(game.state.board, [5, 5, 5, 5, 5, 4, 0, 4, 0, 5, 5, 5, 5, 1]);
}


#[test]
fn capture_test_1() {
    let mut game = Mancala::new(MancalaState { board: [4,0,1,0,4,4, 0, 6,5,4,3,2,1, 0], playerturn: PlayerTurn::Player1 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit2);
    assert_eq!(game.state.board,                                  [4,0,0,0,4,4, 5, 6,5,0,3,2,1 ,0]);
}

#[test]
fn capture_test_2() {
    let mut game = Mancala::new(MancalaState { board: [2,0,0,0,4,4, 0, 6,5,4,3,2,1, 0], playerturn: PlayerTurn::Player1 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit0);
    assert_eq!(game.state.board,                                  [0,1,0,0,4,4, 4, 6,5,4,0,2,1 ,0]);
}

#[test]
fn capture_test_3() {
    let mut game = Mancala::new(MancalaState { board: [2,0,5,9,4,4, 3, 2,0,0,3,2,1, 4], playerturn: PlayerTurn::Player2 }, [
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit7);
    assert_eq!(game.state.board,                                  [2,0,5,0,4,4, 3, 0,1,0,3,2,1, 14]);
}

// #[test]
// fn capture_test_4() {
//     let game = Mancala;
//     let mut state = MancalaState { board: [1,1,2,8,2,0, 10, 8,6,1,0,2,7, 0], playerturn: PlayerTurn::Player2 };
//     game.state.make_move(&mut state, Pit7);
//     assert_eq!(state.board,                             [1,1,2,8,2,0, 10, 8,6,1,0,2,7, 0]);
// }

#[test]
fn end_game_test_1() {
    let mut game = Mancala::new(MancalaState { board: [0,0,0,1,0,0, 3, 2,2,0,3,2,1, 4], playerturn: PlayerTurn::Player1 },[
            Box::new(HumanPlayer::new(0, "Player 1")),
            Box::new(HumanPlayer::new(1, "Player 2")),
    ]);
    game.state.make_move(Pit3);
    assert_eq!(game.state.board,                                  [0,0,0,0,0,0, 6, 0,0,0,0,0,0, 12]);
}

//Test Legal Move.
//Slow Down Move animation
