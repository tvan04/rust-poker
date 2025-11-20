use crate::core::deck::Card;

/// Representation of a player seated at the table.
///
/// Fields are intentionally public to make testing and serialization easy for
/// the simple prototype. Typical usages are:
/// - `id`: unique numeric identifier assigned by the server
/// - `chips`: player's stack size
/// - `hand`: private hole cards (2 cards)
/// - `folded` / `in_round` / `acted`: transient state used by the table
#[derive(Debug, Clone)]
pub struct Player {
    /// Unique player id (assigned by server)
    pub id: usize,
    /// Player display name
    pub name: String,
    /// Current chip stack
    pub chips: u64,
    /// Private hole cards dealt to the player
    pub hand: Vec<Card>,
    /// Whether the player has folded this round
    pub folded: bool,
    /// Player's contribution to the current betting round
    pub current_bet: u64,
    /// Whether the player is currently in the active round
    pub in_round: bool,
    /// Whether the player has acted in the current betting round
    pub acted: bool,
}

impl Player {
    /// Create a new player with starting `chips`.
    pub fn new(id: usize, name: impl Into<String>, chips: u64) -> Self {
        Self {
            id,
            name: name.into(),
            chips,
            hand: Vec::new(),
            folded: false,
            current_bet: 0,
            in_round: false,
            acted: false,
        }
    }

    /// Add received cards to the player's private hand.
    pub fn receive(&mut self, cards: Vec<Card>) {
        self.hand.extend(cards);
    }

    /// Clear per-round hand and transient betting state.
    pub fn clear_hand(&mut self) {
        self.hand.clear();
        self.folded = false;
        self.current_bet = 0;
        self.in_round = false;
        self.acted = false;
    }
}
