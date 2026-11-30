use crate::deck::Deck;
use crate::player::Player;
//the actual 'brains' of the program lives here
// the gui uses this to know what the game state is
pub struct Table {
    //0 is the dealer and 1 is the player
    players: Vec<Player>,
    pub deck: Deck,
    //count tracks the count of the info the player has
    count: i32,
    //pending_count tracks the count of the info the player doesn't have/will get at the end of the round
    pending_count: i32,
    num_decks: usize,
}

impl Table {
    pub fn new(num_decks: usize) -> Self {
        Table {
            // treat the dealer as a bot w/o any money while initialiing the playerlist
            // we say the 0th player is the dealer
            // index one will be the player
            players: vec![Player::new(0)],
            deck: Deck::new(num_decks),
            count: 0,
            pending_count: 0,
            num_decks,
        }
    }

    pub fn place_bet(&mut self, amount: i64) -> bool {
        self.players[1].place_bet(amount)
    }
    //no remove players bc lazyness
    pub fn add_player(&mut self, player: Player) {
        self.players.push(player);
    }
    pub fn get_player(&self, player_index: usize) -> &Player {
        &self.players[player_index]
    }
    //deal a face up card to update the card count
    pub fn deal_to_player(&mut self, player_index: usize) {
        let card = self.deck.deal().unwrap();
        self.count += card.get_count();
        self.players[player_index].recieve(card);
    }
    //need to hide 1/2 cards the dealer gets
    fn deal_hidden_to_dealer(&mut self) {
        let card = self.deck.deal().unwrap();
        self.pending_count += card.get_count();
        self.players[0].recieve(card);
    }
    pub fn get_count(&self) -> i32 {
        self.count
    }
    pub fn start_round(&mut self) {
        //reset all the player's hands and game states
        self.pending_count = 0;
        for player in &mut self.players {
            player.clear_hand();
        }
        // shuffle the deck between rounds when
        // we hit the 75% pen
        if self.deck.needs_shuffling() {
            //might change
            println!("Shuffled deck");
            self.deck = Deck::new(self.num_decks);
            self.count = 0;
        }

        //deal in the way blackjack is delt
        //start left of the dealer then the dealer
        // deal the first card face down
        for pass in 0..2 {
            for i in 1..self.players.len() {
                self.deal_to_player(i);
            }
            if pass == 0 {
                self.deal_to_player(0);
            } else {
                self.deal_hidden_to_dealer();
            }
        }
    }

    //bc the player can't see the dealer's card
    pub fn reveal_dealer(&mut self) {
        self.count += self.pending_count;
        self.pending_count = 0;
    }
    //moved from main.rs to help with readability
    //reveals the hole card, plays the dealer's hand, pays or collects or pushes the bet,
    // and return the result of the round to be displayes
    pub fn end_round(&mut self) -> String {
        let p_total = self.players[1].get_total();
        let p_bj = self.players[1].is_blackjack();
        let bet = self.players[1].get_bet();
        self.reveal_dealer();

        if p_total > 21 {
            return format!("Bust -${}", bet);
        }
        if !p_bj {
            while self.players[0].get_total() < 17 {
                self.deal_to_player(0);
            }
        }
        let d_total = self.players[0].get_total();
        let d_bj = self.players[0].is_blackjack();

        if p_bj && !d_bj {
            self.players[1].win_blackjack();
            format!("Blackjack! You win ${}", bet * 3 / 2)
        } else if d_bj && !p_bj {
            format!("Dealer blackjack. You lose ${}", bet)
        } else if d_total > 21 || p_total > d_total {
            self.players[1].win_bet();
            format!("You win ${}!", bet)
        } else if p_total < d_total {
            format!("Dealer wins. You lose ${}", bet)
        } else {
            self.players[1].push_bet();
            "Push.".to_string()
        }
    }
}
