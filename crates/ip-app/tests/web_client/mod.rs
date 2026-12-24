//! A browser made up by the test: one request at a time while the window runs, and
//! what a picture it got looks like.

#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Instant;

use crate::windows_fake::{LIMIT, Window, frame};

/// The status and the body of one request, the window running meanwhile.
pub fn get(window: &mut Window, address: SocketAddr, path: &str, host: &str) -> (u16, Vec<u8>) {
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    let (answered, at) = channel();
    thread::spawn(move || {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        answered.send(answer).unwrap();
    });
    let started = Instant::now();
    let answer = loop {
        if let Ok(answer) = at.try_recv() {
            break answer;
        }
        assert!(started.elapsed() < LIMIT, "no answer");
        frame(window);
    };
    let end = answer
        .windows(4)
        .position(|four| four == b"\r\n\r\n")
        .unwrap();
    let status = std::str::from_utf8(&answer[9..12]).unwrap();
    (status.parse().unwrap(), answer[end + 4..].to_vec())
}

/// The size of a PNG and whether all its pixels are alike.
pub fn picture(file: &[u8]) -> (u32, u32, bool) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let step = pixels.len() / (info.width as usize * info.height as usize);
    let first = &pixels[..step];
    let alike = pixels.chunks_exact(step).all(|pixel| pixel == first);
    (info.width, info.height, alike)
}

pub fn listening(window: &mut Window) -> SocketAddr {
    let started = Instant::now();
    loop {
        if let Some(address) = window.state().backend().web_address() {
            return address;
        }
        assert!(started.elapsed() < LIMIT, "not listening");
        frame(window);
    }
}
