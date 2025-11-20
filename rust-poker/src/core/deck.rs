use rand::seq::SliceRandom;
use rand::thread_rng;

/// Suits in a standard 52-card deck.
///
/// Public so other modules can reference card suits when rendering or
/// performing suit-based logic (e.g. flush detection).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

/// Ranks in a standard 52-card deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

/// A single playing card (rank + suit).
///
/// `Card` is `Copy` and small; use `short_name()` to get a compact
/// human-friendly representation like `"As"` or `"Td"` (rank + suit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    /// Return a short textual representation of the card.
    ///
    /// Example: `Ace of Spades` -> "A♠", `Ten of Diamonds` -> "T♦".
    pub fn short_name(&self) -> String {
        let r = match self.rank {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "T",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        };
        let s = match self.suit {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        };
        format!("{}{}", r, s)
    }
}

/// A deck of cards maintained as a vector of `Card`.
///
/// The implementation provides shuffling and simple dealing helpers used by
/// the table logic. The deck is not thread-safe; it is intended to be used
/// from a single task that owns the `Table`.
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    /// Create a new shuffled deck (52 cards).
    pub fn new_shuffled() -> Self {
        let mut cards = Vec::with_capacity(52);
        let suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
        let ranks = [
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
            Rank::Seven,
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
            Rank::Ace,
        ];

        for &s in &suits {
            for &r in &ranks {
                cards.push(Card { rank: r, suit: s });
            }
        }

        let mut rng = thread_rng();
        cards.shuffle(&mut rng);
        Self { cards }
    }

    /// Deal a single card from the top (end) of the deck.
    pub fn deal_one(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    /// Deal `n` cards (or as many as remain) and return them as a Vec.
    pub fn deal_many(&mut self, n: usize) -> Vec<Card> {
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            if let Some(c) = self.deal_one() {
                out.push(c);
            }
        }
        out
    }

    /// Return number of remaining cards in the deck.
    pub fn remaining(&self) -> usize {
        self.cards.len()
    }
}
