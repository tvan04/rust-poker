use crate::core::deck::Card;

pub fn format_hand(cards: &[Card]) -> String {
    cards.iter().map(|c| c.short_name()).collect::<Vec<_>>().join(" ")
}
