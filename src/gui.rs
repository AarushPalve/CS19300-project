use crate::card::Card;
use crate::player::Player;
use crate::table::Table;
use macroquad::prelude::*;
//the gui handler. we redraw everything every frame and
// buttons js draw themselves and return true when clicked
//
// store the screens that can be displayed
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    PlayerTurn,
    RoundOver,
}

pub struct Game {
    table: Table,
    screen: Screen,
    //result text like "you win" or "blackjack!"
    message: String,
    //if the count should be shown or not
    show_count: bool,
    //how much the person bet b4 the round
    pending_bet: i64,
}

impl Game {
    pub fn new() -> Self {
        Game {
            table: Table::new(1),
            screen: Screen::Menu,
            message: String::new(),
            show_count: true,
            pending_bet: 0,
        }
    }
    // new shoe and a new $1000 bankroll
    // 'reset' the game by having the user quit and make a new one
    fn start_game(&mut self, num_decks: usize) {
        self.table = Table::new(num_decks);
        //10k to start
        self.table.add_player(Player::new(10000));
        self.pending_bet = 10;
        self.message = "Place your bet".to_string();
        self.screen = Screen::RoundOver;
    }

    fn start_round(&mut self) {
        //bet first n stop if its invalid
        if !self.table.place_bet(self.pending_bet) {
            return;
        }

        self.table.start_round();
        //blackjack ends the round immediately
        if self.table.get_player(1).get_total() >= 21 {
            self.end_round();
        } else {
            self.screen = Screen::PlayerTurn;
        }
    }
    //do the payout in the table n go to the right screen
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
        //draw 6 buttons to indicate the number of decks
        for n in 1..=6usize {
            let x = 120.0 + (n as f32 - 1.0) * 90.0;
            if button(&n.to_string(), x, 240.0, 60.0, 50.0) {
                self.start_game(n);
            }
        }
    }

    fn draw_table(&mut self) {
        //over is for a completed round and the betting phase
        let over = self.screen == Screen::RoundOver;
        let money = self.table.get_player(1).get_money();
        if button("Quit", 680.0, 20.0, 100.0, 40.0) {
            //'reset' the game by having the user make a new one
            self.screen = Screen::Menu;
            return;
        }
        // dealer display, hole card is only shown once the round is over
        let d_label = if over {
            format!("Dealer ({})", self.table.get_player(0).get_total())
        } else {
            "Dealer".to_string()
        };
        //while betting show the amount you are currently betting
        // while playing show how much is on the line
        let shown_bet = if over {
            self.pending_bet
        } else {
            self.table.get_player(1).get_bet()
        };
        draw_text(format!("Bankroll: ${}", money), 500.0, 100.0, 26.0, WHITE);
        draw_text(format!("Bet: ${}", shown_bet), 500.0, 130.0, 26.0, YELLOW);
        draw_text(&d_label, 50.0, 60.0, 30.0, WHITE);
        draw_hand(self.table.get_player(0).get_cards(), 50.0, 70.0, !over);

        // player display
        let p_label = format!("You ({})", self.table.get_player(1).get_total());
        draw_text(&p_label, 50.0, 250.0, 30.0, WHITE);
        draw_hand(self.table.get_player(1).get_cards(), 50.0, 260.0, false);

        // shows the count (toggleable) and amount of cards left in the deck
        // irl the cards left is kinda useless
        let count_text = if self.show_count {
            format!("Count: {}", self.table.get_count())
        } else {
            "Count: hidden".to_string()
        };
        draw_text(
            format!(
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
            if money < 10 {
                //avoid soft lock
                if button("New game", 50.0, 490.0, 200.0, 50.0) {
                    self.screen = Screen::Menu;
                }
            } else {
                self.pending_bet = self.pending_bet.min(money);
                //like a for each loop
                for (i, chip) in [10i64, 20, 50].iter().enumerate() {
                    let x = 270.0 + i as f32 * 110.0;
                    if button(&format!("+{}", chip), x, 490.0, 100.0, 50.0) {
                        self.pending_bet = (self.pending_bet + chip).min(money);
                    }
                    if button(&format!("-{}", chip), x, 545.0, 100.0, 45.0) {
                        self.pending_bet = (self.pending_bet - chip).max(0);
                    }
                }
                if button("Clear", 600.0, 490.0, 100.0, 50.0) {
                    self.pending_bet = 0;
                }
                if self.pending_bet >= 10 && button("Deal", 50.0, 490.0, 200.0, 50.0) {
                    self.start_round();
                }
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

//helpers to draw stuff in macroquad
//
// button drawing helper, only draws itself and returns true when pressed
fn button(label: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx, my) = mouse_position();
    let hover = mx >= x && mx <= x + w && my >= y && my <= y + h;
    draw_rectangle(x, y, w, h, if hover { LIGHTGRAY } else { GRAY });
    draw_rectangle_lines(x, y, w, h, 2.0, BLACK);
    draw_text(label, x + 10.0, y + h / 2.0 + 8.0, 28.0, BLACK);
    hover && is_mouse_button_pressed(MouseButton::Left)
}

// a face down card is none a card is a rectangle
// blue face down and white face up
fn draw_card(card: Option<&Card>, x: f32, y: f32) {
    let fill = if card.is_some() { WHITE } else { DARKBLUE };
    draw_rectangle(x, y, 70.0, 100.0, fill);
    draw_rectangle_lines(x, y, 70.0, 100.0, 2.0, BLACK);
    if let Some(c) = card {
        let color = if c.is_red() { RED } else { BLACK };
        draw_text(c.to_string(), x + 8.0, y + 55.0, 30.0, color);
    }
}
//draw the 2 player's hands on the screen
// hide_second flips the dealer's hole card upside down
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
