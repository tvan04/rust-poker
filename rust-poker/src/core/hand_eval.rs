use crate::core::deck::{Card, Rank, Suit};
use std::cmp::Ordering;

/// HandRank enumerates the canonical poker hand rankings along with the
/// information needed to break ties.
///
/// The variants include the relevant ranks/kickers required for deterministic
/// comparisons (for example, `Pair(rank, kickers)` stores the pair rank and
/// sorted remaining card ranks used as kickers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandRank {
    HighCard(Vec<u8>),   // sorted kickers
    Pair(u8, Vec<u8>),   // pair rank, kickers
    TwoPair(u8, u8, u8), // high pair, low pair, kicker
    Trips(u8, Vec<u8>),  // trips rank, kickers
    Straight(u8),        // high card of straight
    Flush(Vec<u8>),      // sorted ranks in flush
    FullHouse(u8, u8),   // trips rank, pair rank
    Quads(u8, u8),       // quads rank, kicker
    StraightFlush(u8),   // high card of straight flush
}

impl Ord for HandRank {
    fn cmp(&self, other: &Self) -> Ordering {
        use HandRank::*;
        let rank_value = |h: &HandRank| match h {
            StraightFlush(_) => 9,
            Quads(_, _) => 8,
            FullHouse(_, _) => 7,
            Flush(_) => 6,
            Straight(_) => 5,
            Trips(_, _) => 4,
            TwoPair(_, _, _) => 3,
            Pair(_, _) => 2,
            HighCard(_) => 1,
        };
        let rv = rank_value(self);
        let ov = rank_value(other);
        rv.cmp(&ov).then_with(|| match (self, other) {
            (StraightFlush(a), StraightFlush(b)) => a.cmp(b),
            (Quads(a, ka), Quads(b, kb)) => a.cmp(b).then(ka.cmp(kb)),
            (FullHouse(a1, a2), FullHouse(b1, b2)) => a1.cmp(b1).then(a2.cmp(b2)),
            (Flush(v1), Flush(v2)) => v1.cmp(v2),
            (Straight(a), Straight(b)) => a.cmp(b),
            (Trips(a, k1), Trips(b, k2)) => a.cmp(b).then(k1.cmp(k2)),
            (TwoPair(ah, al, ak), TwoPair(bh, bl, bk)) => {
                ah.cmp(bh).then(al.cmp(bl)).then(ak.cmp(bk))
            }
            (Pair(ar, ak), Pair(br, bk)) => ar.cmp(br).then(ak.cmp(bk)),
            (HighCard(a), HighCard(b)) => a.cmp(b),
            _ => Ordering::Equal,
        })
    }
}

impl PartialOrd for HandRank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Map a `Rank` to its numeric value for comparisons (Ace high = 14).
fn rank_value(r: &Rank) -> u8 {
    match r {
        Rank::Two => 2,
        Rank::Three => 3,
        Rank::Four => 4,
        Rank::Five => 5,
        Rank::Six => 6,
        Rank::Seven => 7,
        Rank::Eight => 8,
        Rank::Nine => 9,
        Rank::Ten => 10,
        Rank::Jack => 11,
        Rank::Queen => 12,
        Rank::King => 13,
        Rank::Ace => 14,
    }
}

// Detect the high card of any 5-card consecutive sequence in a sorted
// descending list of unique ranks. Returns `Some(high)` when a straight is
// found (handles the wheel A-2-3-4-5 as high=5).
fn is_consecutive(ranks: &[u8]) -> Option<u8> {
    if ranks.len() < 5 {
        return None;
    }
    // ranks assumed sorted desc and unique
    for i in 0..=(ranks.len() - 5) {
        let window = &ranks[i..i + 5];
        let mut ok = true;
        for j in 0..4 {
            if window[j] != window[j + 1] + 1 {
                ok = false;
                break;
            }
        }
        if ok {
            return Some(window[0]);
        }
    }
    // check wheel A-2-3-4-5
    let has_ace = ranks.contains(&14);
    let wheel = vec![5, 4, 3, 2];
    if has_ace && wheel.iter().all(|v| ranks.contains(v)) {
        return Some(5);
    }
    None
}

// Evaluate exactly five cards and return their HandRank.
//
// This is the core evaluator used by `best_hand_rank` and encodes the
// detection order: straight flush > quads > full house > flush > straight >
// trips > two-pair > pair > high card.
fn evaluate_five(cards: &[Card]) -> HandRank {
    // cards length ==5
    let mut ranks: Vec<u8> = cards.iter().map(|c| rank_value(&c.rank)).collect();
    ranks.sort_unstable_by(|a, b| b.cmp(a));
    let mut counts = std::collections::HashMap::new();
    for &r in &ranks {
        *counts.entry(r).or_insert(0usize) += 1;
    }
    let mut by_count: Vec<(u8, usize)> = counts.into_iter().map(|(k, v)| (k, v)).collect();
    by_count.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    let suits: Vec<Suit> = cards.iter().map(|c| c.suit).collect();
    let is_flush = suits.iter().all(|&s| s == suits[0]);

    let mut uniq = ranks.clone();
    uniq.dedup();
    let straight_high = is_consecutive(&uniq.iter().cloned().collect::<Vec<_>>());

    if is_flush && straight_high.is_some() {
        return HandRank::StraightFlush(straight_high.unwrap());
    }

    match by_count.as_slice() {
        [(r1, 4), (k, 1)] => return HandRank::Quads(*r1, *k),
        [(r1, 3), (r2, 2)] => return HandRank::FullHouse(*r1, *r2),
        _ => {}
    }

    if is_flush {
        return HandRank::Flush(ranks);
    }

    if let Some(h) = straight_high {
        return HandRank::Straight(h);
    }

    match by_count.as_slice() {
        [(r1, 3), (k1, 1), (k2, 1)] => {
            let mut kickers = vec![*k1, *k2];
            kickers.sort_unstable_by(|a, b| b.cmp(a));
            return HandRank::Trips(*r1, kickers);
        }
        [(r1, 2), (r2, 2), (k, 1)] => {
            let (high, low) = if r1 > r2 { (*r1, *r2) } else { (*r2, *r1) };
            return HandRank::TwoPair(high, low, *k);
        }
        [(r1, 2), (k1, 1), (k2, 1), (k3, 1)] => {
            let mut kickers = vec![*k1, *k2, *k3];
            kickers.sort_unstable_by(|a, b| b.cmp(a));
            return HandRank::Pair(*r1, kickers);
        }
        _ => return HandRank::HighCard(ranks),
    }
}

/// Given up to 7 cards (hole + community), return the best 5-card `HandRank`.
pub fn best_hand_rank(cards: &[Card]) -> HandRank {
    // choose best 5-card combination from up to 7 cards
    let n = cards.len();
    assert!(n >= 2);
    if n == 5 {
        return evaluate_five(cards);
    }
    let mut best: Option<HandRank> = None;
    let mut idxs = Vec::new();
    for i in 0..n {
        idxs.push(i);
    }
    // generate combinations of 5 indices
    // simple recursive comb generator
    fn rec(
        cards: &[Card],
        start: usize,
        k: usize,
        cur: &mut Vec<usize>,
        best: &mut Option<HandRank>,
    ) {
        if k == 0 {
            let hand: Vec<Card> = cur.iter().map(|&i| cards[i]).collect();
            let rank = evaluate_five(&hand);
            if let Some(b) = best {
                if rank > *b {
                    *best = Some(rank);
                }
            } else {
                *best = Some(rank);
            }
            return;
        }
        for i in start..=(cards.len() - k) {
            cur.push(i);
            rec(cards, i + 1, k - 1, cur, best);
            cur.pop();
        }
    }
    let mut cur = Vec::new();
    rec(cards, 0, 5, &mut cur, &mut best);
    best.expect("should have best hand")
}
