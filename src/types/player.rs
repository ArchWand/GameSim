use std::sync::mpsc::Sender;

use crate::types::game::{Game, State};

pub trait Player<G: Game>: Send {
	fn choose_move(&self, state: &G::State) -> Option<<G::State as State>::Action>;

	// Interactive players must expose a queue
	fn ui_sender(&self) -> Option<Sender<<G::State as State>::Action>> {
		None
	}
}
