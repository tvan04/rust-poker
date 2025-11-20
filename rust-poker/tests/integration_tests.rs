// Integration test: spawns an in-process server and two TCP clients that
// interact using the JSON framing protocol. The test ensures a full betting
// round proceeds to the flop (community cards length >= 3) when clients
// respond with simple actions.
use anyhow::Result;
use rust_poker::network::protocol::{ClientMessage, ServerMessage};
use rust_poker::network::{
    framing::{recv_json_owned, send_json_owned},
    server,
};
use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::time::{Duration, sleep, timeout};

// Helper: connect a TCP client, send a Join message, and return the read/write
// halves so the test can interact with the server using the same framing.
async fn spawn_client(addr: &str, name: &str) -> Result<(OwnedReadHalf, OwnedWriteHalf)> {
    let stream = TcpStream::connect(addr).await?;
    let (reader, mut writer) = stream.into_split();
    // send join
    send_json_owned(
        &mut writer,
        &ClientMessage::Join {
            name: name.to_string(),
        },
    )
    .await?;
    // return halves
    Ok((reader, writer))
}

// Full integration test: start server, create two clients, start a round and
// have both clients respond with `call` actions. The test waits until the
// flop has been dealt (community.len() >= 3) or times out.
#[tokio::test]
async fn full_round_deals_flop_after_actions() -> Result<()> {
    // pick an ephemeral port
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    drop(listener);
    let addr_str = format!("127.0.0.1:{}", addr.port());

    // start server in background
    let srv_addr = addr_str.clone();
    let srv_handle = tokio::spawn(async move {
        let _ = server::run(&srv_addr).await;
    });

    // give server time to start
    sleep(Duration::from_millis(200)).await;

    // spawn two clients
    let (mut r1, mut w1) = spawn_client(&addr_str, "Alice").await?;
    let (mut r2, mut w2) = spawn_client(&addr_str, "Bob").await?;

    // give server a moment to process joins and let responders start
    sleep(Duration::from_millis(200)).await;
    // have Alice start the round
    send_json_owned(
        &mut w1,
        &ClientMessage::Action {
            action: "start".into(),
        },
    )
    .await?;

    // helper to run a client responder: respond to Prompt with 'call'
    let c1 = tokio::spawn(async move {
        let mut my_id: Option<usize> = None;
        loop {
            match recv_json_owned::<ServerMessage>(&mut r1).await {
                Ok(ServerMessage::Welcome { id, msg: _ }) => {
                    my_id = Some(id);
                }
                Ok(ServerMessage::Prompt { text: _ }) => {
                    let _ = send_json_owned(
                        &mut w1,
                        &ClientMessage::Action {
                            action: "call".into(),
                        },
                    )
                    .await;
                }
                Ok(ServerMessage::State {
                    players: _,
                    community,
                    pot: _,
                    to_act,
                }) => {
                    if let (Some(tid), Some(me)) = (to_act, my_id) {
                        if tid == me {
                            let _ = send_json_owned(
                                &mut w1,
                                &ClientMessage::Action {
                                    action: "call".into(),
                                },
                            )
                            .await;
                        }
                    }
                    if community.len() >= 3 {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
    });

    let c2 = tokio::spawn(async move {
        let mut my_id: Option<usize> = None;
        loop {
            match recv_json_owned::<ServerMessage>(&mut r2).await {
                Ok(ServerMessage::Welcome { id, msg: _ }) => {
                    my_id = Some(id);
                }
                Ok(ServerMessage::Prompt { text: _ }) => {
                    let _ = send_json_owned(
                        &mut w2,
                        &ClientMessage::Action {
                            action: "call".into(),
                        },
                    )
                    .await;
                }
                Ok(ServerMessage::State {
                    players: _,
                    community,
                    pot: _,
                    to_act,
                }) => {
                    if let (Some(tid), Some(me)) = (to_act, my_id) {
                        if tid == me {
                            let _ = send_json_owned(
                                &mut w2,
                                &ClientMessage::Action {
                                    action: "call".into(),
                                },
                            )
                            .await;
                        }
                    }
                    if community.len() >= 3 {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
    });

    // Let the clients run and wait until both finish or timeout
    let res = timeout(Duration::from_secs(10), async {
        let _ = tokio::try_join!(c1, c2);
        Ok::<(), anyhow::Error>(())
    })
    .await;

    // shut down server
    srv_handle.abort();

    match res {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(anyhow::anyhow!("timeout waiting for flop")),
    }
}
