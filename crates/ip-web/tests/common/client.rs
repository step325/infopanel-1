use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// A response as received.
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self
            .headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name));
        found.map(|(_, value)| value.as_str())
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }
}

/// One connection, on which several requests can be sent.
pub struct Client {
    pub stream: TcpStream,
    pending: Vec<u8>,
}

impl Client {
    pub fn connect(address: SocketAddr) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let pending = Vec::new();
        Self { stream, pending }
    }

    pub fn send(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    fn fill(&mut self) -> bool {
        let mut chunk = [0; 4096];
        let read = self.stream.read(&mut chunk).unwrap_or(0);
        self.pending.extend_from_slice(&chunk[..read]);
        read > 0
    }

    /// The next response, or None once the server has closed. `head` says that the
    /// request was a HEAD, whose response announces a body it does not send.
    pub fn answer(&mut self, head: bool) -> Option<Answer> {
        let end = loop {
            if let Some(at) = self.pending.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if !self.fill() {
                return None;
            }
        };
        let text = String::from_utf8(self.pending.drain(..end + 4).collect()).unwrap();
        let mut lines = text.trim_end().split("\r\n");
        let status = lines.next()?.split(' ').nth(1)?.parse().unwrap();
        let headers: Vec<(String, String)> = lines
            .map(|line| line.split_once(": ").unwrap())
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        let mut answer = Answer {
            status,
            headers,
            body: Vec::new(),
        };
        let length: usize = answer.header("Content-Length")?.parse().unwrap();
        let length = if head { 0 } else { length };
        while self.pending.len() < length {
            assert!(self.fill(), "body cut short");
        }
        answer.body = self.pending.drain(..length).collect();
        Some(answer)
    }

    /// Whether the server closes without sending anything more.
    pub fn closed(&mut self) -> bool {
        self.pending.is_empty() && !self.fill()
    }
}

/// One request on a connection of its own.
pub fn request(address: SocketAddr, method: &str, target: &str) -> Answer {
    let mut client = Client::connect(address);
    let text =
        format!("{method} {target} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    client.send(text.as_bytes());
    client.answer(method == "HEAD").unwrap()
}

pub fn get(address: SocketAddr, target: &str) -> Answer {
    request(address, "GET", target)
}
