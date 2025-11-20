// Tests for core table betting logic: posting blinds, betting progression,
// and behavior when a player raises.
use rust_poker::core::player::Player;
use rust_poker::core::table::Table;

// Verify that blinds are posted to the pot, current bet is set to big blind,
// and the `to_act_idx` points to the player after the big blind.
#[test]
fn blinds_posted_and_to_act_set() {
    let mut t = Table::new();
    t.add_player(Player::new(1, "Alice", 100));
    t.add_player(Player::new(2, "Bob", 100));
    t.start_round_with_blinds(1, 2);
    // pot should equal posted blinds
    assert_eq!(t.pot, 3);
    assert_eq!(t.current_bet, 2);
    // small blind (dealer+1) and big blind (dealer+2) marked as acted
    let n = t.players.len();
    let sb = (t.dealer_idx + 1) % n;
    let bb = (t.dealer_idx + 2) % n;
    assert!(t.players[sb].acted);
    assert!(t.players[bb].acted);
    // to_act should be player after big blind
    assert_eq!(t.to_act_idx, Some((bb + 1) % n));
}

// Simulate a simple betting progression where players call until the betting
// round completes, then start a new betting round and ensure flags/counters
// are reset.
#[test]
fn betting_progression_and_new_round_reset() {
    let mut t = Table::new();
    t.add_player(Player::new(1, "A", 100));
    t.add_player(Player::new(2, "B", 100));
    t.start_round_with_blinds(1, 2);

    // first to act should be to_act_idx; perform call for both players
    while !t.betting_round_complete() {
        if let Some(idx) = t.to_act_idx {
            let pid = t.players[idx].id;
            // ignore errors for simplicity
            let _ = t.handle_action(pid, "call");
        } else {
            break;
        }
    }
    assert!(t.betting_round_complete());

    t.begin_new_betting_round();
    assert_eq!(t.current_bet, 0);
    for p in &t.players {
        assert_eq!(p.current_bet, 0);
        assert!(!p.acted);
    }
    assert!(t.to_act_idx.is_some());
}

// When a player raises, other active players should be marked as needing to
// act again (their `acted` flag reset), ensuring the raise forces new action.
#[test]
fn raise_requires_others_to_act() {
    let mut t = Table::new();
    t.add_player(Player::new(1, "P1", 100));
    t.add_player(Player::new(2, "P2", 100));
    t.add_player(Player::new(3, "P3", 100));
    t.start_round_with_blinds(1, 2);

    // find a player currently to act and perform a raise
    if let Some(idx) = t.to_act_idx {
        let pid = t.players[idx].id;
        let _ = t.handle_action(pid, "raise 10");
        // other active players (not folded) should have acted == false
        for (i, p) in t.players.iter().enumerate() {
            if p.in_round && !p.folded && i != idx {
                assert!(
                    !p.acted,
                    "other active player should be required to act after raise"
                );
            }
        }
    } else {
        panic!("no to_act set after start");
    }
}
