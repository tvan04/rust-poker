use anyhow::Result;
use rust_poker::network::framing::{recv_json_owned, send_json_owned};
use rust_poker::network::protocol::{ClientMessage, ServerMessage};
use tokio::net::TcpStream;
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() -> Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:7001".into());

    // spawn two simulated clients (start Bob first so Alice's `start` happens after both joined)
    let b = tokio::spawn(sim_client(
        addr.clone(),
        "Bob".to_string(),
        vec!["call", "check", "check", "check"],
    ));
    sleep(Duration::from_millis(200)).await;
    let a = tokio::spawn(sim_client(
        addr.clone(),
        "Alice".to_string(),
        vec!["start", "call", "check", "check", "check"],
    ));

    let _ = tokio::try_join!(a, b);
    Ok(())
}

async fn sim_client(addr: String, name: String, actions: Vec<&str>) -> Result<()> {
    let stream = TcpStream::connect(&addr).await?;
    // spawn reader
    let (reader, mut writer) = stream.into_split();

    // reader task with notification on showdown
    let mut rdr = reader;
    let name_clone = name.clone();
    let (done_tx, mut done_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    tokio::spawn(async move {
        loop {
            match recv_json_owned::<ServerMessage>(&mut rdr).await {
                Ok(msg) => match msg {
                    ServerMessage::State {
                        players,
                        community,
                        pot,
                        to_act,
                    } => {
                        let names = players
                            .iter()
                            .map(|(_, n, chips, folded)| {
                                format!("{}:{}{}", n, chips, if *folded { "(F)" } else { "" })
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        if let Some(tid) = to_act {
                            println!(
                                "[{}] State players={} community={:?} pot={} to_act={}",
                                name_clone, names, community, pot, tid
                            );
                        } else {
                            println!(
                                "[{}] State players={} community={:?} pot={}",
                                name_clone, names, community, pot
                            );
                        }
                    }
                    ServerMessage::Prompt { text } => println!("[{}] PROMPT: {}", name_clone, text),
                    ServerMessage::Info { text } => {
                        println!("[{}] INFO: {}", name_clone, text);
                        if text.contains("Showdown") || text.contains("winners") {
                            let _ = done_tx.send(());
                        }
                    }
                    ServerMessage::Error { text } => println!("[{}] ERROR: {}", name_clone, text),
                    ServerMessage::Welcome { id, msg } => {
                        println!("[{}] WELCOME: {} ({})", name_clone, msg, id)
                    }
                },
                Err(e) => {
                    eprintln!("[{}] server read error: {}", name_clone, e);
                    break;
                }
            }
        }
    });

    // send join
    send_json_owned(&mut writer, &ClientMessage::Join { name: name.clone() }).await?;
    // give server time
    sleep(Duration::from_millis(200)).await;

    for a in actions {
        println!("[{}] sending {}", name, a);
        send_json_owned(
            &mut writer,
            &ClientMessage::Action {
                action: a.to_string(),
            },
        )
        .await?;
        sleep(Duration::from_millis(300)).await;
    }

    // wait until showdown or timeout
    match tokio::time::timeout(Duration::from_secs(10), async { done_rx.recv().await }).await {
        Ok(Some(_)) => { /* received showdown */ }
        _ => { /* timeout or closed */ }
    }
    Ok(())
}
