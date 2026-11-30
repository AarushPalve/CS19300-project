use crate::card::Card;
//a person playing the game
// either the dealer or the player
// I was origionally gna have random amounts of players
// for each hand but scope
pub struct Player {
    cards: Vec<Card>,
    total: i32, //total card value
    money: i64, //decimals bad for money (in dollars)
    bet: i64,
}

impl Player {
    pub fn new(starting_money: i64) -> Self {
        Player {
            cards: Vec::new(),
            total: 0,
            money: starting_money,
            bet: 0,
        }
    }
    pub fn get_bet(&self) -> i64 {
        self.bet
    }
    //remove money from the player's bankroll and put it "on the table"
    pub fn place_bet(&mut self, amount: i64) -> bool {
        if amount <= 0 || amount > self.money {
            return false;
        }
        self.money -= amount;
        self.bet = amount;
        true
    }
    //the player wins their bet
    pub fn win_bet(&mut self) {
        self.money += self.bet * 2;
        self.bet = 0;
    }
    //the players wins the 3:2 blackjack payout
    // never play 6:5 payout
    pub fn win_blackjack(&mut self) {
        self.money += self.bet + self.bet * 3 / 2;
        self.bet = 0;
    }
    //a push is a tie in blackjack
    pub fn push_bet(&mut self) {
        self.money += self.bet;
        self.bet = 0;
    }
    //the player gets a card
    // we re-calc the total for each card bc aces can be
    // 11 or 1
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
    pub fn get_money(&self) -> i64 {
        self.money
    }
    //reset the players hand to the next round
    pub fn clear_hand(&mut self) {
        self.cards.clear();
        self.total = 0
    }
    pub fn get_total(&self) -> i32 {
        self.total
    }
    //need this bc blackjack pays 3:2
    // p.s never play 6:5 blackjack
    // natural blackjack is an ace and a face cards, this is the
    // easiest way to check for this
    pub fn is_blackjack(&self) -> bool {
        self.cards.len() == 2 && self.total == 21
    }
    pub fn get_cards(&self) -> &[Card] {
        &self.cards
    }
}
