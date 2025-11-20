use crate::core::deck::Card;
use crate::core::deck::Deck;
use crate::core::player::Player;

/// Table represents the game state for a single poker table.
///
/// It holds the seated players, the deck, community cards, pot, and the
/// transient state used during betting (current bet, whose turn it is, etc).
/// The `Table` API is intentionally synchronous and simple — callers should
/// hold a mutable reference (or lock) while performing operations.
pub struct Table {
    /// Players seated at the table (indexable ordering)
    pub players: Vec<Player>,
    /// Deck used to deal cards
    pub deck: Deck,
    /// Community cards on the board (flop/turn/river)
    pub community: Vec<Card>,
    /// Current pot size
    pub pot: u64,
    /// Index of the dealer within `players`
    pub dealer_idx: usize,
    /// Current target bet for the betting round
    pub current_bet: u64,
    /// Index in `players` of the player to act next (if any)
    pub to_act_idx: Option<usize>,
}

impl Table {
    /// Create a new table with an initial shuffled deck.
    pub fn new() -> Self {
        Self {
            players: Vec::new(),
            deck: Deck::new_shuffled(),
            community: Vec::new(),
            pot: 0,
            dealer_idx: 0,
            current_bet: 0,
            to_act_idx: None,
        }
    }

    /// Add a player to the table roster.
    pub fn add_player(&mut self, p: Player) {
        eprintln!("[table] add_player: {} (id={})", p.name, p.id);
        self.players.push(p);
    }

    /// Reset deck and per-round state (prepare for a new hand).
    ///
    /// This clears community cards, pot and per-player transient state.
    pub fn reset_for_round(&mut self) {
        self.deck = Deck::new_shuffled();
        self.community.clear();
        self.pot = 0;
        self.current_bet = 0;
        self.to_act_idx = None;
        for p in &mut self.players {
            p.clear_hand();
        }
    }

    /// Deal hole cards (two) to each player and mark them in-round.
    pub fn deal_hole_cards(&mut self) {
        for p in &mut self.players {
            let cards = self.deck.deal_many(2);
            p.receive(cards);
            p.in_round = true;
        }
        // set defaults so someone can act
        if !self.players.is_empty() {
            // by default, set to the player after dealer
            self.to_act_idx = Some((self.dealer_idx + 1) % self.players.len());
        }
    }

    /// Deal the flop (burn one, deal three community cards).
    pub fn deal_flop(&mut self) {
        // burn
        let _ = self.deck.deal_one();
        self.community.extend(self.deck.deal_many(3));
    }

    /// Begin a new betting round: reset per-player `current_bet` and `acted`.
    ///
    /// Also sets `to_act_idx` to the first active player after the dealer.
    pub fn begin_new_betting_round(&mut self) {
        // reset per-round betting state but keep chips and in_round/folded
        self.current_bet = 0;
        for p in &mut self.players {
            p.current_bet = 0;
            p.acted = false;
        }
        // first to act after dealer
        if !self.players.is_empty() {
            let n = self.players.len();
            for i in 1..=n {
                let idx = (self.dealer_idx + i) % n;
                if self.players[idx].in_round && !self.players[idx].folded {
                    self.to_act_idx = Some(idx);
                    return;
                }
            }
        }
        self.to_act_idx = None;
    }

    /// Deal the turn (burn one, deal one card).
    pub fn deal_turn(&mut self) {
        let _ = self.deck.deal_one();
        self.community.extend(self.deck.deal_many(1));
    }

    /// Deal the river (burn one, deal one card).
    pub fn deal_river(&mut self) {
        let _ = self.deck.deal_one();
        self.community.extend(self.deck.deal_many(1));
    }

    /// Rotate dealer button to next seated player.
    pub fn rotate_dealer(&mut self) {
        if !self.players.is_empty() {
            self.dealer_idx = (self.dealer_idx + 1) % self.players.len();
        }
    }

    /// Start a round by rotating dealer, posting blinds and dealing hole cards.
    ///
    /// `small` and `big` are the blind sizes; posts are capped by player's chips.
    pub fn start_round_with_blinds(&mut self, small: u64, big: u64) {
        self.reset_for_round();
        self.rotate_dealer();
        // post blinds if at least 2 players
        let n = self.players.len();
        if n < 2 {
            return;
        }
        let sb = (self.dealer_idx + 1) % n;
        let bb = (self.dealer_idx + 2) % n;
        {
            let s = &mut self.players[sb];
            let posted = std::cmp::min(s.chips, small);
            s.chips -= posted;
            s.current_bet = posted;
            s.acted = true; // posted small blind counts as an action
            self.pot += posted;
        }
        {
            let b = &mut self.players[bb];
            let posted = std::cmp::min(b.chips, big);
            b.chips -= posted;
            b.current_bet = posted;
            b.acted = true; // posted big blind counts as an action
            self.pot += posted;
        }
        self.current_bet = big;
        // first to act preflop: player after big blind
        self.to_act_idx = Some((bb + 1) % n);
        // deal cards
        self.deal_hole_cards();
    }

    /// Find a player's index by their `id`.
    pub fn player_index_by_id(&self, id: usize) -> Option<usize> {
        self.players.iter().position(|p| p.id == id)
    }

    /// Advance the `to_act_idx` to the next active player.
    pub fn advance_turn(&mut self) {
        if self.players.is_empty() {
            self.to_act_idx = None;
            return;
        }
        if let Some(mut i) = self.to_act_idx {
            let n = self.players.len();
            for _ in 0..n {
                i = (i + 1) % n;
                let p = &self.players[i];
                if p.in_round && !p.folded {
                    self.to_act_idx = Some(i);
                    return;
                }
            }
            self.to_act_idx = None;
        }
    }

    /// Handle a textual player action (`fold`, `check`, `call`, `bet <amt>`, `raise <amt>`).
    ///
    /// Returns `Ok(info)` on success where `info` is a short human-readable string
    /// describing what happened, or `Err` with an error message for invalid actions.
    pub fn handle_action(&mut self, player_id: usize, action: &str) -> Result<String, String> {
        let idx = self
            .player_index_by_id(player_id)
            .ok_or_else(|| "player not at table".to_string())?;
        if Some(idx) != self.to_act_idx {
            return Err("not your turn".into());
        }

        let parts: Vec<&str> = action.split_whitespace().collect();
        match parts.get(0).map(|s| *s) {
            Some("fold") => {
                self.players[idx].folded = true;
                self.players[idx].in_round = false;
                self.players[idx].acted = true;
                self.advance_turn();
                Ok(format!("player {} folded", self.players[idx].name))
            }
            Some("check") => {
                // only valid if player's current_bet equals current_bet
                if self.players[idx].current_bet == self.current_bet {
                    self.players[idx].acted = true;
                    self.advance_turn();
                    Ok(format!("player {} checked", self.players[idx].name))
                } else {
                    Err("cannot check, need to call or raise".into())
                }
            }
            Some("call") => {
                let need = self
                    .current_bet
                    .saturating_sub(self.players[idx].current_bet);
                let take = std::cmp::min(need, self.players[idx].chips);
                self.players[idx].chips -= take;
                self.players[idx].current_bet += take;
                self.pot += take;
                self.players[idx].acted = true;
                self.advance_turn();
                Ok(format!("player {} called {}", self.players[idx].name, take))
            }
            Some("bet") => {
                if let Some(amount_str) = parts.get(1) {
                    if let Ok(amount) = amount_str.parse::<u64>() {
                        if amount > self.players[idx].chips {
                            return Err("not enough chips".into());
                        }
                        self.players[idx].chips -= amount;
                        self.players[idx].current_bet += amount;
                        self.current_bet = self.players[idx].current_bet;
                        self.pot += amount;
                        // reset acted for others so they must respond to this bet
                        for (i, p) in self.players.iter_mut().enumerate() {
                            if i != idx && p.in_round && !p.folded {
                                p.acted = false;
                            }
                        }
                        self.players[idx].acted = true;
                        self.advance_turn();
                        return Ok(format!("player {} bet {}", self.players[idx].name, amount));
                    }
                }
                Err("invalid bet syntax".into())
            }
            Some("raise") => {
                if let Some(amount_str) = parts.get(1) {
                    if let Ok(amount) = amount_str.parse::<u64>() {
                        let need = self
                            .current_bet
                            .saturating_sub(self.players[idx].current_bet)
                            + amount;
                        if need > self.players[idx].chips {
                            return Err("not enough chips to raise".into());
                        }
                        self.players[idx].chips -= need;
                        self.players[idx].current_bet += need;
                        self.current_bet = self.players[idx].current_bet;
                        self.pot += need;
                        // other active players must act again
                        for (i, p) in self.players.iter_mut().enumerate() {
                            if i != idx && p.in_round && !p.folded {
                                p.acted = false;
                            }
                        }
                        self.players[idx].acted = true;
                        self.advance_turn();
                        return Ok(format!(
                            "player {} raised {}",
                            self.players[idx].name, amount
                        ));
                    }
                }
                Err("invalid raise syntax".into())
            }
            Some("start") => {
                // start handling delegated elsewhere
                Ok("round started".into())
            }
            _ => Err("unknown action".into()),
        }
    }

    /// Return true when the current betting round is complete.
    ///
    /// A betting round is complete when only one player remains, or when all
    /// active players have acted and their `current_bet` matches `current_bet`.
    pub fn betting_round_complete(&self) -> bool {
        // If only one player remains in_round (others folded), betting round complete
        let active: Vec<&Player> = self
            .players
            .iter()
            .filter(|p| p.in_round && !p.folded)
            .collect();
        if active.len() <= 1 {
            return true;
        }
        // All active players have acted and matched current_bet (or are all-in)
        for p in active {
            if !p.acted {
                return false;
            }
            if p.current_bet != self.current_bet && p.chips > 0 {
                return false;
            }
        }
        true
    }

    /// Resolve showdown: evaluate hands for remaining players and distribute the pot.
    ///
    /// Returns a vector of `(player_id, player_name)` for the winners who received
    /// a share of the pot. (Note: current implementation splits the main pot
    /// evenly among winners and does not handle side-pots.)
    pub fn resolve_showdown(&mut self) -> Vec<(usize, String)> {
        use crate::core::hand_eval::HandRank;
        use crate::core::hand_eval::best_hand_rank;
        // collect contenders
        let mut best: Option<(HandRank, Vec<usize>)> = None;
        let mut results = Vec::new();
        for (i, p) in self.players.iter().enumerate() {
            if !p.in_round || p.folded {
                continue;
            }
            // build 7-card set
            let mut cards = p.hand.clone();
            cards.extend(self.community.clone());
            let rank = best_hand_rank(&cards);
            if let Some((ref br, ref ids)) = best {
                if rank > *br {
                    best = Some((rank, vec![i]));
                } else if rank == *br {
                    let mut v = ids.clone();
                    v.push(i);
                    best = Some((br.clone(), v));
                }
            } else {
                best = Some((rank, vec![i]));
            }
        }
        if let Some((_, winners)) = best {
            let share = if winners.is_empty() {
                0
            } else {
                self.pot / (winners.len() as u64)
            };
            for &wi in &winners {
                self.players[wi].chips += share;
                results.push((self.players[wi].id, self.players[wi].name.clone()));
            }
            self.pot = 0;
        }
        results
    }
}
