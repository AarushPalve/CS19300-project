mod card;
mod deck;
mod gui;
mod player;
mod table;

use macroquad::prelude::*;

#[macroquad::main("Blackjack Trainer")]
async fn main() {
    let mut game = gui::Game::new();
    loop {
        clear_background(DARKGREEN);
        game.update();
        next_frame().await
    }
}
