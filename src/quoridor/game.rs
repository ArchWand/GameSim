use std::fmt;
use std::writeln;

use crate::types::game::{Game, State, PlayerTurn};
use crate::types::player::Player;
use crate::util::bitset::BitSet;
use Orientation::*;

#[derive(Clone, Copy)]
pub enum QuoridorMove {
    MovePawn {
        direction: Direction,
    },
    PlaceFence {
        position: Position,
        orientation: Orientation,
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

impl Direction {
    const DIRS: [Direction; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    const fn delta(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Orientation {
    Horizontal = 0,
    Vertical,
}

impl TryFrom<usize> for Orientation {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(Horizontal),
            1  => Ok(Vertical),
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

    /// Adjacent position, or None if out of bounds
    fn step(&self, dir: Direction, rows: usize, cols: usize) -> Option<Position> {
        let (dr, dc) = dir.delta();
        let new_row = self.row.checked_add_signed(dr)?;
        let new_col = self.col.checked_add_signed(dc)?;
        (new_row < rows && new_col < cols).then_some(Position::new(new_row, new_col))
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

#[derive(Clone, Copy)]
pub struct QuoridorState {
    pub fence_arr: BitSet<4>, // 1-wide fence tiles
    pub fence_set: BitSet<1>, // fence centers
    pub players: [Position; 2],
    pub player_fences: [u8; 2],
    pub playerturn: PlayerTurn,
    pub jump_orientation: Option<Orientation>,
}

impl QuoridorState {
    const FENCE_ARR_WIDTH: usize = 10;
    const FENCE_SET_WIDTH: usize = 8;

    pub fn new() -> Self {
        Self {
            fence_arr: BitSet::<4>::new(), // ceil(10 * 10 * 2) = 256
            fence_set: BitSet::<1>::new(), // 8 * 8 = 64
            players: [Position::new(0, 4), Position::new(8, 4)],
            player_fences: [10; 2],
            playerturn: PlayerTurn::Player1,
            jump_orientation: None,
        }
    }

    pub const fn set_index(row: usize, col: usize) -> usize {
        row * Self::FENCE_SET_WIDTH + col
    }

    pub const fn arr_index(row: usize, col: usize, orientation: Orientation) -> usize {
        2 * (row * Self::FENCE_ARR_WIDTH + col) + orientation as usize
    }

    fn is_fenced(&self, pos: Position, dir: Direction) -> bool {
        let Position { row, col } = pos;

        let (r, c, orientation) = match dir {
            Direction::Up    => (row,   col, Horizontal),
            Direction::Down  => (row+1, col, Horizontal),
            Direction::Left  => (row,   col, Vertical),
            Direction::Right => (row, col+1, Vertical),
        };

        self.fence_arr.contains(Self::arr_index(r, c, orientation))
    }

    pub fn is_jump(&self) -> bool {
        self.jump_orientation.is_some()
    }
}

impl fmt::Display for QuoridorState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "     0   1   2   3   4   5   6   7  ")?;

        for row in 0..9 {
            write!(f, "   ")?;
            for col in 0..9 {
                let cell = match Position::new(row, col) {
                    p if self.players[0] == p => '1',
                    p if self.players[1] == p => '2',
                    _ => '.',
                };
                write!(f, "{cell}")?;

                if col == 8 { break; } // Fencepost problem
                let fenced = self.fence_arr.contains(Self::arr_index(row, col, Vertical));
                f.write_str(if fenced { " | " } else { "   " })?;
            }
            writeln!(f, " ")?;

            if row == 8 { break; } // Fencepost problem
            write!(f, "{row} ")?;
            for col in 0..9 {
                let has_fence = self.fence_arr.contains(Self::arr_index(row + 1, col, Horizontal));
                f.write_str(if has_fence { "---" } else { "   " })?;

                if col == 8 { break; } // Fencepost problem
                let has_center = self.fence_set.contains(Self::set_index(row, col));
                f.write_str(if has_center { "+" } else { " " })?;
            }
            writeln!(f)?;
        }

        writeln!(f, "Turn: {:?}", self.playerturn)?;
        writeln!(
            f,
            "Fences left: player 1 = {}, player 2 = {}",
            self.player_fences[0], self.player_fences[1]
        )
    }
}

impl State for QuoridorState {
    type Action = QuoridorMove;

    fn make_move(&mut self, action: Self::Action) {
        // If invalid, don't do it
        if !self.is_valid_move(action) {
            return;
        }

        // Matching moving the pawn
            // Move the pawn
            // If standing on another pawn
                // If possible, jump over
                // Else, find jump_orientation and potential spots.
                    // Potential spots must not be fenced and not have a pawn on it.
                    // If 1 spot, go so
                    // Else, save jump_orientation and end the move
        // Otherwise place a fence
    }

    fn get_player_turn(&self) -> PlayerTurn {
        self.playerturn
    }

    fn is_valid_move(&self, action: Self::Action) -> bool {
        match action {
            QuoridorMove::MovePawn { direction } => {
                if let Some(jump) = self.jump_orientation {
                    return match direction {
                        Direction::Up | Direction::Down => jump == Vertical,
                        Direction::Left | Direction::Right => jump == Horizontal,
                    }
                }
                if self.is_fenced(self.players[self.playerturn as usize], direction) {
                    false
                } else if todo!("stepping would land you on the other pawn") { // Jump over
                    if todo!("is_fenced") {
                        if todo!("not fenced on at least one side to either side of the other pawn")
                            && todo!("not occupied by a pawn on that same side") {
                                true
                            } else {
                                false
                        }
                    } else if todo!("will not land on another pawn") {
                        true
                    } else {
                        true
                    }
                } else { // Open space
                    true
                }
            }
            QuoridorMove::PlaceFence {
                position: pos,
                orientation: o,
            } => {
                !self.is_jump()
                    && self.player_fences[self.playerturn as usize] > 0
                    && self.fence_arr.contains(Self::arr_index(pos.row, pos.col, Horizontal))
                    && self.fence_arr.contains(Self::arr_index(pos.row, pos.col, Vertical))
                    && todo!("fence is not within 2 with a fence of the same orientation {o:?}")
                    && todo!("there still exists a path for all players to the end once the fence is placed")
                        // Is there a better way than running A* on all squares?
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
                [ Horizontal, Vertical, ]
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
