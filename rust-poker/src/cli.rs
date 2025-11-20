use crate::core::deck::Card;

pub fn render_card(card: &Card) -> String {
    card.short_name()
}

pub fn render_hand(cards: &[Card]) -> String {
    cards.iter().map(render_card).collect::<Vec<_>>().join(" ")
}

pub fn format_hand(cards: &[Card]) -> String {
    cards
        .iter()
        .map(|c| c.short_name())
        .collect::<Vec<_>>()
        .join(" ")
}
