mod card;
mod deck;
mod gui;
mod player;
mod table;

use macroquad::prelude::*;
//just contains the game loop and title
// also checks for clicks for the buttons in the gui
#[macroquad::main("Blackjack Trainer")]
async fn main() {
    let mut game = gui::Game::new();
    loop {
        clear_background(DARKGREEN);
        game.update();
        next_frame().await
    }
}
