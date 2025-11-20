// Tests that exercise edge-case tiebreakers in the hand evaluator.
// These tests verify that kicker comparisons and two-pair kicker tie
// resolution behave as expected when hands have the same primary rank.
use rust_poker::core::deck::{Card, Rank, Suit};
use rust_poker::core::hand_eval::best_hand_rank;

// Verify that when two hands have the same pair, the kickers determine
// the winner (higher kicker sequence wins).
#[test]
fn pair_kicker_comparison() {
    // Pair of Aces with kickers K,Q,J
    let h1 = vec![
        Card {
            rank: Rank::Ace,
            suit: Suit::Spades,
        },
        Card {
            rank: Rank::Ace,
            suit: Suit::Hearts,
        },
        Card {
            rank: Rank::King,
            suit: Suit::Diamonds,
        },
        Card {
            rank: Rank::Queen,
            suit: Suit::Clubs,
        },
        Card {
            rank: Rank::Jack,
            suit: Suit::Clubs,
        },
    ];

    // Pair of Aces with kickers K,Q,T (weaker)
    let h2 = vec![
        Card {
            rank: Rank::Ace,
            suit: Suit::Spades,
        },
        Card {
            rank: Rank::Ace,
            suit: Suit::Hearts,
        },
        Card {
            rank: Rank::King,
            suit: Suit::Diamonds,
        },
        Card {
            rank: Rank::Queen,
            suit: Suit::Clubs,
        },
        Card {
            rank: Rank::Ten,
            suit: Suit::Clubs,
        },
    ];

    let r1 = best_hand_rank(&h1);
    let r2 = best_hand_rank(&h2);
    assert!(r1 > r2, "Expected h1 > h2 (kicker tiebreak)");
}

// Verify two-pair tie-breaking: when both hands have identical two pairs,
// the remaining kicker card should decide the winner.
#[test]
fn two_pair_vs_two_pair_kicker() {
    // Two pair: K,K and J,J with kicker 9
    let h1 = vec![
        Card {
            rank: Rank::King,
            suit: Suit::Spades,
        },
        Card {
            rank: Rank::King,
            suit: Suit::Hearts,
        },
        Card {
            rank: Rank::Jack,
            suit: Suit::Diamonds,
        },
        Card {
            rank: Rank::Jack,
            suit: Suit::Clubs,
        },
        Card {
            rank: Rank::Nine,
            suit: Suit::Clubs,
        },
    ];

    // Two pair: K,K and J,J with kicker 8 (weaker)
    let h2 = vec![
        Card {
            rank: Rank::King,
            suit: Suit::Spades,
        },
        Card {
            rank: Rank::King,
            suit: Suit::Hearts,
        },
        Card {
            rank: Rank::Jack,
            suit: Suit::Diamonds,
        },
        Card {
            rank: Rank::Jack,
            suit: Suit::Clubs,
        },
        Card {
            rank: Rank::Eight,
            suit: Suit::Clubs,
        },
    ];

    let r1 = best_hand_rank(&h1);
    let r2 = best_hand_rank(&h2);
    assert!(r1 > r2, "Expected h1 > h2 (two-pair kicker)");
}
