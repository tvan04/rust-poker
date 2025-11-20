// Hand evaluator unit tests: verify classification and comparisons for
// high-ranking hands and special cases like the wheel straight.
use rust_poker::core::deck::{Card, Rank, Suit};
use rust_poker::core::hand_eval::{HandRank, best_hand_rank};

// Small helper to construct cards in tests.
fn c(r: Rank, s: Suit) -> Card {
    Card { rank: r, suit: s }
}

// Confirm that a straight flush outranks four-of-a-kind and that the
// wheel (A-2-3-4-5) is recognized as a 5-high straight.
#[test]
fn straight_flush_beats_quads_and_detects_wheel() {
    let sf = vec![
        c(Rank::Nine, Suit::Spades),
        c(Rank::Eight, Suit::Spades),
        c(Rank::Seven, Suit::Spades),
        c(Rank::Six, Suit::Spades),
        c(Rank::Five, Suit::Spades),
    ];
    let sf_rank = best_hand_rank(&sf);
    assert!(matches!(sf_rank, HandRank::StraightFlush(9)));

    // Four of a kind (quads) 10s
    let quads = vec![
        c(Rank::Ten, Suit::Clubs),
        c(Rank::Ten, Suit::Diamonds),
        c(Rank::Ten, Suit::Hearts),
        c(Rank::Ten, Suit::Spades),
        c(Rank::Ace, Suit::Spades),
    ];
    let q_rank = best_hand_rank(&quads);
    assert!(matches!(q_rank, HandRank::Quads(10, _)));

    // SF should beat quads
    assert!(sf_rank > q_rank);

    // Test wheel straight A-2-3-4-5
    let wheel = vec![
        c(Rank::Ace, Suit::Hearts),
        c(Rank::Two, Suit::Clubs),
        c(Rank::Three, Suit::Diamonds),
        c(Rank::Four, Suit::Spades),
        c(Rank::Five, Suit::Hearts),
    ];
    let w_rank = best_hand_rank(&wheel);
    // straight high is 5 for the wheel
    assert!(matches!(w_rank, HandRank::Straight(5)));
}
