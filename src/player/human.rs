pub struct HumanPlayer {
	id: u8,
	name: String
}

impl Player<Mancala> for HumanPlayer {
	fn id(&self) -> u8 { self.id }

	fn choose_move(&self, state: &MancalaState) -> PocketChoice {
		todo!()
	}
}

