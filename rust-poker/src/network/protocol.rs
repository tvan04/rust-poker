use serde::{Deserialize, Serialize};

/// Messages sent from clients to the server.
///
/// - `Join { name }` tells the server the client's display name.
/// - `Action { action }` is a textual action (fold, call, bet 10, etc.) used by the simple protocol.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ClientMessage {
    Join { name: String },
    Action { action: String },
}

/// Messages sent from the server to clients.
///
/// `State` carries a lightweight snapshot of the table (players, community cards,
/// pot and id of the player to act). `Prompt` and `Info` are used to request a
/// decision or convey short text messages. `Welcome` is sent to provide the
/// assigned player id on connect.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ServerMessage {
    Welcome {
        id: usize,
        msg: String,
    },
    // players: (id, name, chips, folded)
    State {
        players: Vec<(usize, String, u64, bool)>,
        community: Vec<String>,
        pot: u64,
        to_act: Option<usize>,
    },
    Prompt {
        text: String,
    },
    Info {
        text: String,
    },
    Error {
        text: String,
    },
}
