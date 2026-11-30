use crate::card::{Card, Rank, Suit};
use rand::RngExt;
pub struct Player {
    cards: Vec<Card>,
    total: i32, //total card value
    money: i64, //decimals bad for money (in dollars)
    is_bot: bool,
    bet: i64,
}

impl Player {
    pub fn new(starting_money: i64, is_a_bot: bool) -> Self {
        Player {
            cards: Vec::new(),
            total: 0,
            money: starting_money,
            is_bot: is_a_bot,
            bet: 0,
        }
    }
    pub fn get_bet(&self) -> i64 {
        self.bet
    }
    pub fn place_bet(&mut self, amount: i64) -> bool {
        if amount <= 0 || amount > self.money {
            return false;
        }
        self.money -= amount;
        self.bet = amount;
        true
    }
    pub fn win_bet(&mut self) {
        self.money += self.bet * 2;
        self.bet = 0;
    }
    pub fn win_blackjack(&mut self) {
        self.money += self.bet + self.bet * 3 / 2;
        self.bet = 0;
    }
    //a push is a tie in blackjack
    pub fn push_bet(&mut self) {
        self.money += self.bet;
        self.bet = 0;
    }
    pub fn recieve(&mut self, card: Card) {
        self.cards.push(card);
        let mut total = 0;
        let mut aces = 0;
        //update total we need to re-add everything bc aces
        for c in &self.cards {
            total += c.value() as i32;
            if c.is_ace() {
                aces += 1;
            }
        }
        //handle aces
        while total > 21 && aces > 0 {
            total -= 10;
            aces -= 1;
        }
        self.total = total;
    }

    pub fn add_money(&mut self, money: i64) {
        if (money >= 0) {
            self.money += money;
        }
    }
    pub fn get_money(&self) -> i64 {
        self.money
    }
    pub fn remove_money(&mut self, money: i64) {
        if (money >= 0 && money <= self.money) {
            self.money -= money;
        }
    }
    pub fn is_bot(&self) -> bool {
        self.is_bot
    }
    pub fn clear_hand(&mut self) {
        self.cards.clear();
        self.total = 0
    }
    pub fn get_total(&self) -> i32 {
        self.total
    }
    //need this bc blackjack pays 3:2
    // p.s never play 6:5 blackjack
    pub fn is_blackjack(&self) -> bool {
        self.cards.len() == 2 && self.total == 21
    }
    pub fn show_hand(&self) -> String {
        self.cards
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<String>>()
            .join(" ")
    }

    pub fn show_upcard(&self) -> String {
        self.cards[0].to_string()
    }
    pub fn get_cards(&self) -> &[Card] {
        &self.cards
    }
}
