use crate::card::Card;
use crate::player::Player;
use crate::table::Table;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    PlayerTurn,
    RoundOver,
}

pub struct Game {
    table: Table,
    screen: Screen,
    message: String,
    show_count: bool,
}

impl Game {
    pub fn new() -> Self {
        Game {
            table: Table::new(1),
            screen: Screen::Menu,
            message: String::new(),
            show_count: true,
        }
    }

    fn start_game(&mut self, num_decks: usize) {
        self.table = Table::new(num_decks);
        //start w/ 10k
        self.table.add_player(Player::new(1000000, false));
        self.start_round();
    }

    fn start_round(&mut self) {
        //even tho this is the only time we call start round it makes more
        // sense to have it in player bc
        self.table.start_round();
        if self.table.get_player(1).get_total() >= 21 {
            self.end_round();
        } else {
            self.screen = Screen::PlayerTurn;
        }
    }

    fn end_round(&mut self) {
        self.message = self.table.end_round();
        self.screen = Screen::RoundOver;
    }

    // re-draw once per frae
    pub fn update(&mut self) {
        match self.screen {
            Screen::Menu => self.draw_menu(),
            _ => self.draw_table(),
        }
    }

    fn draw_menu(&mut self) {
        draw_text("Blackjack Trainer", 220.0, 120.0, 50.0, WHITE);
        draw_text("How many decks?", 270.0, 200.0, 30.0, WHITE);
        for n in 1..=6usize {
            let x = 120.0 + (n as f32 - 1.0) * 90.0;
            if button(&n.to_string(), x, 240.0, 60.0, 50.0) {
                self.start_game(n);
            }
        }
    }

    fn draw_table(&mut self) {
        let over = self.screen == Screen::RoundOver;
        if button("Quit", 680.0, 20.0, 100.0, 40.0) {
            //'reset' the game by having the user make a new one
            self.screen = Screen::Menu;
            return;
        }
        // dealer logic
        let d_label = if over {
            format!("Dealer ({})", self.table.get_player(0).get_total())
        } else {
            "Dealer".to_string()
        };
        draw_text(&d_label, 50.0, 60.0, 30.0, WHITE);
        draw_hand(self.table.get_player(0).get_cards(), 50.0, 70.0, !over);

        // player logic
        let p_label = format!("You ({})", self.table.get_player(1).get_total());
        draw_text(&p_label, 50.0, 250.0, 30.0, WHITE);
        draw_hand(self.table.get_player(1).get_cards(), 50.0, 260.0, false);

        // info bar
        let count_text = if self.show_count {
            format!("Count: {}", self.table.get_count())
        } else {
            "Count: hidden".to_string()
        };
        draw_text(
            &format!(
                "{}   |   Cards left: {}",
                count_text,
                self.table.deck.cards_remaining()
            ),
            50.0,
            410.0,
            28.0,
            YELLOW,
        );
        //let the user see the count
        // toggleable for training purposes
        if button("Toggle count", 560.0, 385.0, 200.0, 40.0) {
            self.show_count = !self.show_count;
        }

        // let the user hit stand or switch rounds
        if over {
            draw_text(&self.message, 50.0, 450.0, 40.0, WHITE);
            if button("Next round", 50.0, 490.0, 200.0, 50.0) {
                self.start_round();
            }
        } else {
            if button("Hit", 50.0, 490.0, 120.0, 50.0) {
                self.table.deal_to_player(1);
                if self.table.get_player(1).get_total() >= 21 {
                    self.end_round();
                }
            }
            if button("Stand", 190.0, 490.0, 120.0, 50.0) {
                self.end_round();
            }
        }
    }
}

//-

fn button(label: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx, my) = mouse_position();
    let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
    draw_rectangle(x, y, w, h, if hover { LIGHTGRAY } else { GRAY });
    draw_rectangle_lines(x, y, w, h, 2.0, BLACK);
    draw_text(label, x + 10.0, y + h / 2.0 + 8.0, 28.0, BLACK);
    hover && is_mouse_button_pressed(MouseButton::Left)
}

// None = face-down card
fn draw_card(card: Option<&Card>, x: f32, y: f32) {
    let fill = if card.is_some() { WHITE } else { DARKBLUE };
    draw_rectangle(x, y, 70.0, 100.0, fill);
    draw_rectangle_lines(x, y, 70.0, 100.0, 2.0, BLACK);
    if let Some(c) = card {
        let color = if c.is_red() { RED } else { BLACK };
        draw_text(&c.to_string(), x + 8.0, y + 55.0, 30.0, color);
    }
}

fn draw_hand(cards: &[Card], x: f32, y: f32, hide_second: bool) {
    for (i, c) in cards.iter().enumerate() {
        let cx = x + i as f32 * 80.0;
        if hide_second && i == 1 {
            draw_card(None, cx, y);
        } else {
            draw_card(Some(c), cx, y);
        }
    }
}
