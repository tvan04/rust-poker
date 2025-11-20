// Tests focused on `Table` helper semantics such as resetting betting flags
// and ensuring blinds/hole cards behave correctly when a round begins.
use rust_poker::core::player::Player;
use rust_poker::core::table::Table;

// Ensure `begin_new_betting_round` resets per-player flags and current bets
// and sets a player to act according to the dealer position.
#[test]
fn begin_new_betting_round_resets_flags_and_sets_to_act() {
    let mut t = Table::new();
    // add two players
    t.add_player(Player::new(1, "Alice", 100));
    t.add_player(Player::new(2, "Bob", 100));

    // set both as in_round and mark acted true
    for p in &mut t.players {
        p.in_round = true;
        p.acted = true;
        p.current_bet = 10;
    }

    // set dealer to 0 so first to act will be player 1 (index 1)
    t.dealer_idx = 0;
    t.begin_new_betting_round();

    assert_eq!(t.current_bet, 0);
    for p in &t.players {
        assert_eq!(p.current_bet, 0);
        assert_eq!(p.acted, false);
    }
    assert!(t.to_act_idx.is_some());
}

// Verify that starting a round with blinds posts chips to the pot, deals
// two hole cards to each player, and marks blind-posting players as acted.
#[test]
fn blinds_count_as_acted_and_hole_cards_dealt() {
    let mut t = Table::new();
    t.add_player(Player::new(1, "Alice", 100));
    t.add_player(Player::new(2, "Bob", 100));

    // start a round with blinds
    t.start_round_with_blinds(5, 10);
    // pot should be sum of blinds
    assert!(t.pot >= 15);
    // both players should have two cards
    assert_eq!(t.players.iter().filter(|p| p.hand.len() == 2).count(), 2);
    // blinds were marked as acted
    let acted_count = t.players.iter().filter(|p| p.acted).count();
    assert!(acted_count >= 1);
}
