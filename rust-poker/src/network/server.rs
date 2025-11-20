use crate::core::player::Player;
use crate::core::table::Table;
use crate::network::framing::{recv_json_owned, send_json_owned};
use crate::network::protocol::{ClientMessage, ServerMessage};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc};

type Shared = Arc<Mutex<Table>>;
type Clients = Arc<Mutex<HashMap<usize, mpsc::UnboundedSender<ServerMessage>>>>;

/// Run the poker server listening on `addr`.
///
/// This function accepts TCP connections, assigns incremental numeric ids to
/// clients, and spawns a task to handle each client. The server uses a small
/// text-based JSON protocol (see `protocol.rs`) and holds the single shared
/// `Table` inside a `Mutex`.
pub async fn run(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("Server listening on {}", addr);

    let table = Arc::new(Mutex::new(Table::new()));
    let clients: Clients = Arc::new(Mutex::new(HashMap::new()));
    let mut next_id = 1usize;

    loop {
        let (socket, _peer) = listener.accept().await?;
        let tbl = table.clone();
        let cls = clients.clone();
        let id = next_id;
        next_id += 1;
        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, tbl, cls, id).await {
                eprintln!("client {} error: {}", id, e);
            }
        });
    }
}

/// Handle a single connected client: read join, then loop processing actions.
async fn handle_client(
    stream: TcpStream,
    table: Shared,
    clients: Clients,
    id: usize,
) -> Result<()> {
    let (mut reader, writer) = stream.into_split();

    // channel for server -> this client
    let (tx, mut rx) = mpsc::unbounded_channel::<ServerMessage>();

    // register client sender
    {
        let mut c = clients.lock().await;
        c.insert(id, tx.clone());
    }

    // spawn writer task: forward messages from rx to TCP write half
    let mut w = writer;
    let cls_for_writer = clients.clone();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Err(e) = send_json_owned(&mut w, &msg).await {
                eprintln!("write to client {} failed: {}", id, e);
                // remove dead client entry
                let mut c = cls_for_writer.lock().await;
                c.remove(&id);
                break;
            }
        }
    });

    // Send welcome
    if let Some(sender) = clients.lock().await.get(&id) {
        let _ = sender.send(ServerMessage::Welcome {
            id,
            msg: "Welcome to Rust Poker".into(),
        });
    }

    // expect join
    match recv_json_owned::<ClientMessage>(&mut reader).await? {
        ClientMessage::Join { name } => {
            let mut t = table.lock().await;
            let player = Player::new(id, name.clone(), 100);
            t.add_player(player);
            eprintln!(
                "[server] player joined: {} (id={}), total players={}",
                name,
                id,
                t.players.len()
            );
            broadcast_state(&clients, &t).await;
        }
        _ => {
            if let Some(sender) = clients.lock().await.get(&id) {
                let _ = sender.send(ServerMessage::Error {
                    text: "Expected Join".into(),
                });
            }
            return Ok(());
        }
    }

    // main loop: read messages and handle actions
    loop {
        match tokio::time::timeout(
            std::time::Duration::from_secs(60),
            recv_json_owned::<ClientMessage>(&mut reader),
        )
        .await
        {
            Ok(Ok(msg)) => match msg {
                ClientMessage::Action { action } => {
                    // handle action
                    let mut t = table.lock().await;
                    if action == "start" || action == "next" {
                        t.start_round_with_blinds(10, 20);
                        // send private hands
                        send_private_hands(&clients, &t).await;
                        broadcast_state(&clients, &t).await;
                        // prompt to_act
                        if let Some(idx) = t.to_act_idx {
                            if let Some(pid) = t.players.get(idx) {
                                prompt_player(&clients, pid.id, "Your turn").await;
                            }
                        }
                        continue;
                    }

                    match t.player_index_by_id(id) {
                        Some(_) => match t.handle_action(id, &action) {
                            Ok(info) => {
                                broadcast_info(&clients, &info).await;
                                // check if only one left
                                let active_count =
                                    t.players.iter().filter(|p| p.in_round && !p.folded).count();
                                if active_count == 1 {
                                    // award pot to remaining
                                    let winner = t
                                        .players
                                        .iter()
                                        .find(|p| p.in_round && !p.folded)
                                        .unwrap()
                                        .id;
                                    if let Some(winner_idx) = t.player_index_by_id(winner) {
                                        let amt = t.pot;
                                        t.players[winner_idx].chips += amt;
                                        t.pot = 0;
                                        broadcast_info(
                                            &clients,
                                            &format!(
                                                "Player {} wins {} (others folded)",
                                                t.players[winner_idx].name, amt
                                            ),
                                        )
                                        .await;
                                    }
                                    broadcast_state(&clients, &t).await;
                                    continue;
                                }

                                // if betting round complete, advance street or showdown
                                if t.betting_round_complete() {
                                    if t.community.is_empty() {
                                        t.deal_flop();
                                        t.begin_new_betting_round();
                                        broadcast_info(&clients, "Flop dealt").await;
                                        broadcast_state(&clients, &t).await;
                                    } else if t.community.len() == 3 {
                                        t.deal_turn();
                                        t.begin_new_betting_round();
                                        broadcast_info(&clients, "Turn dealt").await;
                                        broadcast_state(&clients, &t).await;
                                    } else if t.community.len() == 4 {
                                        t.deal_river();
                                        t.begin_new_betting_round();
                                        broadcast_info(&clients, "River dealt").await;
                                        broadcast_state(&clients, &t).await;
                                    } else if t.community.len() == 5 {
                                        // showdown
                                        let winners = t.resolve_showdown();
                                        let names: Vec<String> =
                                            winners.iter().map(|(_, n)| n.clone()).collect();
                                        broadcast_info(
                                            &clients,
                                            &format!("Showdown winners: {}", names.join(", ")),
                                        )
                                        .await;
                                        broadcast_state(&clients, &t).await;
                                    }
                                } else {
                                    // prompt next player
                                    if let Some(idx) = t.to_act_idx {
                                        if let Some(pid) = t.players.get(idx) {
                                            prompt_player(&clients, pid.id, "Your turn").await;
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                if let Some(sender) = clients.lock().await.get(&id) {
                                    let _ = sender.send(ServerMessage::Error { text: e });
                                }
                            }
                        },
                        None => {
                            if let Some(sender) = clients.lock().await.get(&id) {
                                let _ = sender.send(ServerMessage::Error {
                                    text: "not seated".into(),
                                });
                            }
                        }
                    }
                }
                ClientMessage::Join { name } => {
                    if let Some(sender) = clients.lock().await.get(&id) {
                        let _ = sender.send(ServerMessage::Error {
                            text: format!("Already joined as {}", name),
                        });
                    }
                }
            },
            Ok(Err(e)) => {
                eprintln!("recv error for {}: {}", id, e);
                // remove client sender
                clients.lock().await.remove(&id);
                // mark player as folded / out of round
                let mut t = table.lock().await;
                if let Some(idx) = t.player_index_by_id(id) {
                    t.players[idx].folded = true;
                    t.players[idx].in_round = false;
                }
                broadcast_info(&clients, &format!("Player {} disconnected", id)).await;
                broadcast_state(&clients, &t).await;
                break;
            }
            Err(_) => {
                // timeout: send state to this client
                let t = table.lock().await;
                if let Some(sender) = clients.lock().await.get(&id) {
                    let players = t
                        .players
                        .iter()
                        .map(|p| (p.id, p.name.clone(), p.chips, p.folded))
                        .collect();
                    let community = t.community.iter().map(|c| c.short_name()).collect();
                    let to_act = t
                        .to_act_idx
                        .map(|idx| t.players.get(idx).map(|p| p.id))
                        .flatten();
                    let _ = sender.send(ServerMessage::State {
                        players,
                        community,
                        pot: t.pot,
                        to_act,
                    });
                }
            }
        }
    }

    // cleanup
    clients.lock().await.remove(&id);
    Ok(())
}

/// Broadcast a `State` snapshot to all connected clients.
async fn broadcast_state(clients: &Clients, table: &Table) {
    let players = table
        .players
        .iter()
        .map(|p| (p.id, p.name.clone(), p.chips, p.folded))
        .collect();
    let community = table.community.iter().map(|c| c.short_name()).collect();
    let to_act = table
        .to_act_idx
        .map(|idx| table.players.get(idx).map(|p| p.id))
        .flatten();
    let msg = ServerMessage::State {
        players,
        community,
        pot: table.pot,
        to_act,
    };
    let mut dead: Vec<usize> = Vec::new();
    let mut c = clients.lock().await;
    for (id, tx) in c.iter() {
        if tx.send(msg.clone()).is_err() {
            dead.push(*id);
        }
    }
    for id in dead {
        c.remove(&id);
    }
}

/// Broadcast an informational text message to all clients.
async fn broadcast_info(clients: &Clients, text: &str) {
    let msg = ServerMessage::Info {
        text: text.to_string(),
    };
    let mut dead: Vec<usize> = Vec::new();
    let mut c = clients.lock().await;
    for (id, tx) in c.iter() {
        if tx.send(msg.clone()).is_err() {
            dead.push(*id);
        }
    }
    for id in dead {
        c.remove(&id);
    }
}

/// Send a `Prompt` message to a specific player (by id).
async fn prompt_player(clients: &Clients, player_id: usize, text: &str) {
    let mut c = clients.lock().await;
    if let Some(tx) = c.get(&player_id) {
        if tx
            .send(ServerMessage::Prompt {
                text: text.to_string(),
            })
            .is_err()
        {
            c.remove(&player_id);
        }
    }
}

/// Send private hands to each player (Info message containing their hole cards).
async fn send_private_hands(clients: &Clients, table: &Table) {
    let mut dead: Vec<usize> = Vec::new();
    let mut c = clients.lock().await;
    for p in &table.players {
        if let Some(tx) = c.get(&p.id) {
            let hand = p
                .hand
                .iter()
                .map(|c| c.short_name())
                .collect::<Vec<_>>()
                .join(" ");
            if tx
                .send(ServerMessage::Info {
                    text: format!("Your hand: {}", hand),
                })
                .is_err()
            {
                dead.push(p.id);
            }
        }
    }
    for id in dead {
        c.remove(&id);
    }
}
