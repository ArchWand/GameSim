use std::fmt;
use std::writeln;

use crate::types::game::{Game, State, PlayerTurn};
use crate::types::player::Player;

#[derive(Clone, Copy)]
pub enum QuoridorMove {
    MovePawn {
        direction: Direction,
    },
    PlaceFence {
        position: Position,
        orientation: FenceOrientation,
    },
}

impl fmt::Display for QuoridorMove {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::MovePawn { direction } => {
                writeln!(f, "Move pawn {:?}", direction)
            }
            Self::PlaceFence {
                position,
                orientation,
            } => {
                writeln!(f, "Place a {:?} fence at {}", orientation, position)
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub enum FenceOrientation {
    Horizontal = 0,
    Vertical,
}

impl TryFrom<usize> for FenceOrientation {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(FenceOrientation::Horizontal),
            1  => Ok(FenceOrientation::Vertical),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

impl Position {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

#[derive(Clone, Copy)]
pub struct QuoridorState {
    pub fences: [[[bool; 2]; 8]; 8],
    pub player1: Position,
    pub player2: Position,
    pub player1fences: u8,
    pub player2fences: u8,
    pub playerturn: PlayerTurn,
}

impl QuoridorState {
    fn new() -> Self {
        Self {
            fences: [[[false; 2]; 8]; 8],
            player1: Position::new(0, 4),
            player2: Position::new(8, 4),
            player1fences: 10,
            player2fences: 10,
            playerturn: PlayerTurn::Player1,
        }
    }
}

impl fmt::Display for QuoridorState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "     0   1   2   3   4   5   6   7  ")?;

        for row in 0..9 {
            write!(f, "   ")?;
            for col in 0..9 {
                let cell = match Position::new(row, col) {
                    p if self.player1 == p => '1',
                    p if self.player2 == p => '2',
                    _ => '.',
                };
                write!(f, "{cell}")?;

                if col == 8 { break; } // Fencepost paradox
                let fenced = (self.fences[row][col][FenceOrientation::Vertical as usize]) ||
                    (row > 0 && self.fences[row - 1][col][FenceOrientation::Vertical as usize]);
                f.write_str(if fenced { " | " } else { "   " })?;
            }
            writeln!(f, " ")?;


            if row == 8 { break; } // Fencepost paradox
            let mut line = [' '; 36];
            line[0] = char::from(b'0' + row as u8);

            for col in 0..8 {
                let mid = 4 * (col + 1);
                if self.fences[row][col][FenceOrientation::Horizontal as usize] {
                    line[mid - 3..=mid + 3].fill('-');
                }
                if self.fences[row][col][FenceOrientation::Vertical as usize] {
                    line[mid] = '|';
                }
            }

            let line: String = line.iter().collect();
            writeln!(f, "{row}{line}");
        }

        writeln!(f, "Turn: {:?}", self.playerturn)?;
        writeln!(
            f,
            "Fences left: player 1 = {}, player 2 = {}",
            self.player1fences, self.player2fences
        )
    }
}

impl State for QuoridorState {
    type Action = QuoridorMove;

    fn make_move(&mut self, action: Self::Action) {
        todo!();
    }

    fn get_player_turn(&self) -> PlayerTurn {
        self.playerturn
    }

    fn is_valid_move(&self, action: Self::Action) -> bool {
        match action {
            QuoridorMove::MovePawn { direction } => {
                todo!();
            }
            QuoridorMove::PlaceFence {
                position,
                orientation,
            } => {
                todo!();
            }
        }
    }

    fn valid_moves(&self) -> Vec<Self::Action> {
        let pawn_moves = [
            QuoridorMove::MovePawn { direction: Direction::Up },
            QuoridorMove::MovePawn { direction: Direction::Down },
            QuoridorMove::MovePawn { direction: Direction::Left },
            QuoridorMove::MovePawn { direction: Direction::Right },
        ].into_iter();

        let fence_moves = (0..8).flat_map(|row| {
            (0..8).flat_map(move |col| {
                [ FenceOrientation::Horizontal, FenceOrientation::Vertical, ]
                    .into_iter()
                    .map(move |orientation| {
                        QuoridorMove::PlaceFence {
                            position: Position::new(row, col),
                            orientation,
                        }
                    })
            })
        });

        pawn_moves.chain(fence_moves)
            .filter(|&action| self.is_valid_move(action))
            .collect()
    }
}

pub struct Quoridor {
    pub state: QuoridorState,
    pub players: [Box<dyn Player<Quoridor>>; 2],
}

impl Quoridor {
    pub fn new(players: [Box<dyn Player<Quoridor>>; 2]) -> Self {
        Self {
            // 14 slots, 4 stones per pit
            state: QuoridorState::new(),
            players,
        }
    }
}

impl Game for Quoridor {
    type State = QuoridorState;

    fn run(&mut self, mut on_move: impl FnMut(&Self::State)) -> () {
        loop {
            println!("{}", self.state);
            let player = &self.players[self.state.playerturn as usize];
            let Some(action) = player.choose_move(&self.state) else {
                break; // Game over
            };
            self.state.make_move(action);
            on_move(&self.state);
        }
    }
}
