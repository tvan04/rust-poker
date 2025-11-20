use anyhow::Context;
use bytes::{BufMut, BytesMut};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

/// Network framing helpers: length-prefixed JSON messages.
///
/// The protocol used across the project is a 4-byte big-endian length prefix
/// followed by a JSON payload. These helpers provide convenience wrappers for
/// reading/writing `Serialize`/`DeserializeOwned` messages.
pub async fn send_json<T: Serialize>(stream: &mut TcpStream, msg: &T) -> anyhow::Result<()> {
    let payload = serde_json::to_vec(msg)?;
    let mut buf = BytesMut::with_capacity(4 + payload.len());
    buf.put_u32(payload.len() as u32);
    buf.extend_from_slice(&payload);
    stream.write_all(&buf).await?;
    Ok(())
}

/// Receive a framed JSON message from a `TcpStream` and deserialize it.
pub async fn recv_json<T: DeserializeOwned>(stream: &mut TcpStream) -> anyhow::Result<T> {
    let mut len_buf = [0u8; 4];
    stream
        .read_exact(&mut len_buf)
        .await
        .context("reading len")?;
    let len = u32::from_be_bytes(len_buf) as usize;
    let mut payload = vec![0u8; len];
    stream
        .read_exact(&mut payload)
        .await
        .context("reading payload")?;
    let msg = serde_json::from_slice(&payload)?;
    Ok(msg)
}

/// Send a framed JSON message using an owned write half (used by server writer tasks).
pub async fn send_json_owned<T: Serialize>(
    writer: &mut OwnedWriteHalf,
    msg: &T,
) -> anyhow::Result<()> {
    let payload = serde_json::to_vec(msg)?;
    let mut buf = BytesMut::with_capacity(4 + payload.len());
    buf.put_u32(payload.len() as u32);
    buf.extend_from_slice(&payload);
    writer.write_all(&buf).await?;
    Ok(())
}

/// Receive a framed JSON message from an owned read half.
pub async fn recv_json_owned<T: DeserializeOwned>(reader: &mut OwnedReadHalf) -> anyhow::Result<T> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .context("reading len")?;
    let len = u32::from_be_bytes(len_buf) as usize;
    let mut payload = vec![0u8; len];
    reader
        .read_exact(&mut payload)
        .await
        .context("reading payload")?;
    let msg = serde_json::from_slice(&payload)?;
    Ok(msg)
}
