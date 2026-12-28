//! A plain HTTP client that sends any host name.

use std::io;
use std::net::SocketAddr;

use serde_json::Value;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

/// What the trainer answered.
#[derive(Debug)]
pub(crate) struct Answer {
    pub(crate) status: u16,
    pub(crate) body: String,
}

/// Opens an address as a browser does.
pub(crate) async fn get(address: SocketAddr, path: &str) -> io::Result<Answer> {
    ask(address, &address.to_string(), &format!("GET {path}"), "").await
}

/// Sends a JSON body as the page does.
pub(crate) async fn post(address: SocketAddr, path: &str, body: &Value) -> Answer {
    let line = format!("POST {path}");
    ask(address, &address.to_string(), &line, &body.to_string())
        .await
        .unwrap()
}

/// Sends a request under a host name and reads the whole answer.
pub(crate) async fn ask(
    address: SocketAddr,
    host: &str,
    line: &str,
    body: &str,
) -> io::Result<Answer> {
    let mut stream = TcpStream::connect(address).await?;
    let length = body.len();
    let request = [
        format!("{line} HTTP/1.1"),
        format!("Host: {host}"),
        "Connection: close".to_owned(),
        "Content-Type: application/json".to_owned(),
        format!("Content-Length: {length}\r\n\r\n{body}"),
    ]
    .join("\r\n");
    stream.write_all(request.as_bytes()).await?;
    let mut text = String::new();
    stream.read_to_string(&mut text).await?;
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head.split(' ').nth(1).and_then(|code| code.parse().ok());
    Ok(Answer {
        status: status.ok_or(io::ErrorKind::InvalidData)?,
        body: body.to_owned(),
    })
}
