// Unit tests for `Deck` behavior: shuffling, dealing, and uniqueness of
// cards drawn from the deck.
use rust_poker::core::deck::Deck;
use std::collections::HashSet;

// Ensure a freshly shuffled deck contains 52 cards, deals the requested
// number of cards, and that drawn cards are unique.
#[test]
fn deck_has_52_unique_cards_and_deals() {
    let mut d = Deck::new_shuffled();
    assert_eq!(d.remaining(), 52);

    let drawn = d.deal_many(5);
    assert_eq!(drawn.len(), 5);
    assert_eq!(d.remaining(), 47);
    // ensure uniqueness among drawn cards
    let mut seen = HashSet::new();
    for c in drawn {
        let key = c.short_name();
        assert!(seen.insert(key), "duplicate card drawn");
    }
}
