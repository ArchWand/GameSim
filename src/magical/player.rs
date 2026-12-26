use crate::{magical::magicalgame::{MagicalAction, MagicalAthletes, MagicalState}, types::player::Player};

pub struct HumanPlayer;

impl HumanPlayer {
	pub fn new(id: u8, name: &str) -> Self {
		Self { }
	}
}

impl Player<MagicalAthletes> for HumanPlayer {
	fn choose_move(&self, state: &MagicalState) -> Option<MagicalAction> {
		return None;
	}
	
	fn is_interactive(&self) -> bool {
		true
	}
}
