mod types;
mod mancala;
mod quoridor;
mod util;

#[cfg(test)]
mod tests;

use types::game::Game;
use quoridor::game::Quoridor;
use quoridor::player::*;

fn main() {
    // Force the UI to render
    const SHOW_UI: bool = false;

    let mut quoridor: Quoridor = Quoridor::new([
        Box::new(HumanPlayer::new(0, "Player 1".to_string())),
        Box::new(HumanPlayer::new(1, "Player 2".to_string())),
        // Box::new(UiPlayer::new()),
        // Box::new(RandomPlayer),
        // Box::new(MinimaxPlayer::<SumSideAndStore>::new()),
        // Box::new(MinimaxPlayer::<StoreDiffAndWin>::new()),
    ]);

    let inputs = [quoridor.players[0].ui_sender(), quoridor.players[1].ui_sender()];

    // Terminal only
    if inputs.iter().all(Option::is_none) && !SHOW_UI {
        println!("here0");
        quoridor.run(|_| {});
    } else {
        // eframe::run_native(
        //     "Mancala",
        //     eframe::NativeOptions::default(),
        //     Box::new(move |cc| Ok(Box::new(App::new(quoridor, inputs, cc.egui_ctx.clone())))),
        // ).unwrap_or_else(|_| {
        //     println!("There was a rendering Error")
        // });
    }
}
