use crate::network::framing::{recv_json_owned, send_json_owned};
use crate::network::protocol::{ClientMessage, ServerMessage};
use anyhow::Result;
use crossterm::event::{self, Event as CEvent, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Span, Spans};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use std::io;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedReadHalf;
use tokio::sync::Mutex;

#[derive(Default, Clone)]
struct UiState {
    // (id, name, chips, folded)
    players: Vec<(usize, String, u64, bool)>,
    community: Vec<String>,
    pot: u64,
    messages: Vec<String>,
    prompt: Option<String>,
    my_hand: Option<String>,
    my_id: Option<usize>,
    to_act: Option<usize>,
}

pub async fn run(addr: &str, name: &str) -> Result<()> {
    // connect
    let stream = TcpStream::connect(addr).await?;
    let (reader, mut writer) = stream.into_split();

    let state = Arc::new(Mutex::new(UiState::default()));

    // spawn reader task that updates UI state
    let state_r = state.clone();
    tokio::spawn(async move {
        if let Err(e) = reader_loop(reader, state_r).await {
            eprintln!("reader loop error: {}", e);
        }
    });

    // send join
    send_json_owned(
        &mut writer,
        &ClientMessage::Join {
            name: name.to_string(),
        },
    )
    .await?;

    // enter terminal UI mode on main thread
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    let backend = CrosstermBackend::new(&mut stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut input = String::new();

    loop {
        // draw
        {
            let st = state.lock().await.clone();
            terminal.draw(|f| {
                let size = f.size();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(4),
                        Constraint::Length(3),
                    ])
                    .split(size);

                // header: community + pot
                let header = Paragraph::new(Spans::from(vec![
                    Span::styled(
                        "Community: ",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(st.community.join(" ")),
                    Span::raw("   "),
                    Span::styled(
                        format!("Pot: {}", st.pot),
                        Style::default().fg(Color::LightBlue),
                    ),
                ]))
                .block(Block::default().borders(Borders::ALL).title("Table"));
                f.render_widget(header, chunks[0]);

                // your hand area
                let hand_text = st.my_hand.clone().unwrap_or_else(|| "--".into());
                let hand_para = Paragraph::new(Spans::from(vec![
                    Span::styled(
                        "Your Hand: ",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(hand_text, Style::default().fg(Color::White)),
                ]))
                .block(Block::default().borders(Borders::ALL).title("You"));
                f.render_widget(hand_para, chunks[1]);

                // middle: players left, messages right
                let mid = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
                    .split(chunks[2]);

                let players: Vec<ListItem> = st
                    .players
                    .iter()
                    .map(|(id, name, chips, folded)| {
                        let label = if *folded {
                            format!("{} (folded) - {} chips", name, chips)
                        } else {
                            format!("{} - {} chips", name, chips)
                        };
                        if Some(*id) == st.to_act {
                            let span = Span::styled(
                                label.clone(),
                                Style::default()
                                    .fg(Color::Black)
                                    .bg(Color::Yellow)
                                    .add_modifier(Modifier::BOLD),
                            );
                            ListItem::new(Spans::from(vec![span]))
                        } else {
                            ListItem::new(Spans::from(vec![Span::raw(label.clone())]))
                        }
                    })
                    .collect();
                let players_list = List::new(players).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Players (yellow = to act)"),
                );
                f.render_widget(players_list, mid[0]);

                let msgs: Vec<ListItem> = st
                    .messages
                    .iter()
                    .rev()
                    .take(100)
                    .map(|m| ListItem::new(Spans::from(vec![Span::raw(m.clone())])))
                    .collect();
                let msgs_list =
                    List::new(msgs).block(Block::default().borders(Borders::ALL).title("Messages"));
                f.render_widget(msgs_list, mid[1]);

                // input
                let prompt = st
                    .prompt
                    .clone()
                    .unwrap_or_else(|| "Type action (fold/check/call/bet X/raise X)".into());
                let input_para = Paragraph::new(Spans::from(vec![Span::styled(
                    format!("{}: {}", prompt, input),
                    Style::default().fg(Color::White),
                )]))
                .block(Block::default().borders(Borders::ALL).title("Input"));
                f.render_widget(input_para, chunks[3]);
            })?;
        }

        // handle input events (blocking poll)
        if event::poll(std::time::Duration::from_millis(200))? {
            if let CEvent::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char(c) => {
                        input.push(c);
                    }
                    KeyCode::Backspace => {
                        input.pop();
                    }
                    KeyCode::Enter => {
                        let cmd = input.trim().to_string();
                        if cmd == "quit" || cmd == "exit" {
                            break;
                        }
                        if !cmd.is_empty() {
                            // send action
                            let _ = send_json_owned(
                                &mut writer,
                                &ClientMessage::Action {
                                    action: cmd.clone(),
                                },
                            )
                            .await;
                            // also append local message
                            let mut s = state.lock().await;
                            s.messages.push(format!("You: {}", cmd));
                        }
                        input.clear();
                    }
                    KeyCode::Esc => {
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    // cleanup
    disable_raw_mode()?;
    terminal.clear()?;
    Ok(())
}

async fn reader_loop(mut reader: OwnedReadHalf, state: Arc<Mutex<UiState>>) -> Result<()> {
    loop {
        match recv_json_owned::<ServerMessage>(&mut reader).await {
            Ok(msg) => {
                let mut s = state.lock().await;
                match msg {
                    ServerMessage::State {
                        players,
                        community,
                        pot,
                        to_act,
                    } => {
                        s.players = players;
                        s.community = community;
                        s.pot = pot;
                        s.to_act = to_act;
                    }
                    ServerMessage::Prompt { text } => {
                        s.prompt = Some(text.clone());
                        s.messages.push(format!("PROMPT: {}", text));
                    }
                    ServerMessage::Info { text } => {
                        s.messages.push(format!("INFO: {}", text));
                        // if it's your hand, capture it
                        if text.starts_with("Your hand:") {
                            s.my_hand = Some(text.replace("Your hand: ", ""));
                        }
                    }
                    ServerMessage::Error { text } => {
                        s.messages.push(format!("ERROR: {}", text));
                    }
                    ServerMessage::Welcome { id, msg } => {
                        s.messages.push(format!("WELCOME: {} ({})", msg, id));
                        s.my_id = Some(id);
                    }
                }
            }
            Err(e) => {
                let mut s = state.lock().await;
                s.messages.push(format!("Disconnected: {}", e));
                break;
            }
        }
    }
    Ok(())
}
