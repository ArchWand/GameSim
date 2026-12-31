mod types;
mod mancala;
mod quoridor;
mod util;

#[cfg(test)]
mod tests;

use types::game::Game;
use mancala::game::Mancala;
use mancala::player::*;
use mancala::ui::App;
use util::minimax::{StoreDiffAndWin};

use quoridor::game::QuoridorState;

fn main() {
    println!("{}", QuoridorState::new());

    // Force the UI to render
    const SHOW_UI: bool = true;

    let mut mancala: Mancala = Mancala::new([
        // Box::new(HumanPlayer::new(0, "Player 1")),
        // Box::new(HumanPlayer::new(1, "Player 2")),
        Box::new(UiPlayer::new()),
        // Box::new(RandomPlayer),
        // Box::new(MinimaxPlayer::<SumSideAndStore>::new()),
        Box::new(MinimaxPlayer::<StoreDiffAndWin>::new()),
    ]);

    let inputs = [mancala.players[0].ui_sender(), mancala.players[1].ui_sender()];

    // Terminal only
    if inputs.iter().all(Option::is_none) && !SHOW_UI {
        mancala.run(|_| {});
    } else {
        eframe::run_native(
            "Mancala",
            eframe::NativeOptions::default(),
            Box::new(move |cc| Ok(Box::new(App::new(mancala, inputs, cc.egui_ctx.clone())))),
        ).unwrap_or_else(|_| {
            println!("There was a rendering Error")
        });
    }
}
