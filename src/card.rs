use std::fmt;

//tels Rust that we can treat them
// like primatives (kinda not rlly)
// an enum is a custom data type
/*
 *  card contains its suit and rank (numbered cards store a number)
 *  the blackjack number value, color, and count are functions in the
 *  card impl
 */
#[derive(Copy, Clone, Debug)]
pub enum Rank {
    Number(u8),
    Jack,
    Queen,
    King,
    Ace,
}
#[derive(Copy, Clone, Debug)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}
//for the toString
impl fmt::Display for Rank {
    // fn fmt is the name of the function to display
    // &self gives it the rank object that called this (read only)\
    // f: &mut fmt::Formatter<'_> is the output buffer (actually writes the string)
    // fmt::Result is an enum that gives ok or an error
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rank::Number(num) => write!(f, "{}", num),
            Rank::Jack => write!(f, "J"),
            Rank::Queen => write!(f, "Q"),
            Rank::King => write!(f, "K"),
            Rank::Ace => write!(f, "A"),
        }
    }
}
impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            //macroquad doesn't recognize the special chars from b4
            // use short names bc they need to fit on the card
            Suit::Spades => write!(f, "S"),
            Suit::Hearts => write!(f, "H"),
            Suit::Diamonds => write!(f, "D"),
            Suit::Clubs => write!(f, "C"),
        }
    }
}
//holds the enums
#[derive(Copy, Clone)] //add this bc we need to copy card in our shuffle method
pub struct Card {
    suit: Suit,
    rank: Rank,
}

impl Card {
    //like a contstructor
    pub fn new(suit: Suit, rank: Rank) -> Self {
        Self { suit, rank }
    }
    //to String method ... debating implimenting
    // this here, may remove
    // needs to be short to fit on the card on screen
    pub fn to_string(&self) -> String {
        format!("{}{}", self.rank, self.suit)
    }
    //will need for card coutning
    // the match (like a switch) shows the hi-lo values
    // of each card type
    pub fn get_count(&self) -> i32 {
        match self.rank {
            Rank::Number(2..=6) => 1,
            Rank::Number(7..=9) => 0,
            Rank::Number(10) => -1,
            Rank::Ace | Rank::Jack | Rank::King | Rank::Queen => -1,
            _ => 0,
        }
    }
    //blackjack value of a card, aces are assumed to be 11
    // and the system wil make them into 1 if the player is gna
    // bust
    pub fn value(&self) -> u8 {
        match self.rank {
            Rank::Number(n) => n,
            Rank::Jack | Rank::Queen | Rank::King => 10,
            Rank::Ace => 11,
        }
    }
    //aces are weird and I need to handle that now
    pub fn is_ace(&self) -> bool {
        match self.rank {
            Rank::Ace => true,
            _ => false,
        }
    }
    //to draw the color of the card
    pub fn is_red(&self) -> bool {
        match self.suit {
            Suit::Clubs | Suit::Spades => false,
            _ => true,
        }
    }
}
