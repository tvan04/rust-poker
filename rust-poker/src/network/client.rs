use crate::network::framing::{recv_json_owned, send_json_owned};
use crate::network::protocol::{ClientMessage, ServerMessage};
use anyhow::Result;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;

pub async fn run(addr: &str, name: &str) -> Result<()> {
    let stream = TcpStream::connect(addr).await?;
    // split stream so we can read and write concurrently
    let (mut reader, mut writer) = stream.into_split();

    // spawn task to read server messages
    tokio::spawn(async move {
        loop {
            match recv_json_owned::<ServerMessage>(&mut reader).await {
                Ok(m) => match m {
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
                                "State: players={} community={:?} pot={}  to_act={}",
                                names, community, pot, tid
                            );
                        } else {
                            println!(
                                "State: players={} community={:?} pot={}",
                                names, community, pot
                            );
                        }
                    }
                    ServerMessage::Prompt { text } => println!("PROMPT: {}", text),
                    ServerMessage::Info { text } => println!("INFO: {}", text),
                    ServerMessage::Error { text } => println!("ERROR: {}", text),
                    ServerMessage::Welcome { id, msg } => println!("WELCOME: {} ({})", msg, id),
                },
                Err(e) => {
                    eprintln!("server read error: {}", e);
                    break;
                }
            }
        }
    });

    // send Join
    send_json_owned(
        &mut writer,
        &ClientMessage::Join {
            name: name.to_string(),
        },
    )
    .await?;

    // main loop: read stdin and send actions using writer
    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let cmd = line.trim();
        if cmd.is_empty() {
            continue;
        }
        if cmd == "quit" || cmd == "exit" {
            break;
        }
        send_json_owned(
            &mut writer,
            &ClientMessage::Action {
                action: cmd.to_string(),
            },
        )
        .await?;
    }

    Ok(())
}
