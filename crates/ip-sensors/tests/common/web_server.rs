//! A small HTTP server that plays LibreHardwareMonitor.
// Each test binary uses only part of this module.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// What to answer to a request: the status and the body, or nothing at all.
type Answer = Option<(u16, String)>;

pub struct FakeServer {
    pub port: u16,
    requests: Arc<Mutex<Vec<String>>>,
    leaving: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl FakeServer {
    pub fn start(answer: impl Fn(&str) -> Answer + Send + 'static) -> Self {
        Self::on(TcpListener::bind("127.0.0.1:0").unwrap(), answer)
    }

    pub fn on(listener: TcpListener, answer: impl Fn(&str) -> Answer + Send + 'static) -> Self {
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let leaving = Arc::new(AtomicBool::new(false));
        let (seen, stop) = (Arc::clone(&requests), Arc::clone(&leaving));
        let thread = thread::spawn(move || serve(&listener, &answer, &seen, &stop));
        Self {
            port,
            requests,
            leaving,
            thread: Some(thread),
        }
    }

    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        self.leaving.store(true, Ordering::SeqCst);
        // Wakes the accept.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        let _ = self.thread.take().unwrap().join();
    }
}

fn serve(
    listener: &TcpListener,
    answer: &dyn Fn(&str) -> Answer,
    seen: &Mutex<Vec<String>>,
    stop: &AtomicBool,
) {
    let mut unanswered = Vec::new();
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        if stop.load(Ordering::SeqCst) {
            return;
        }
        let request = head(&mut stream);
        seen.lock().unwrap().push(request.clone());
        match answer(&request) {
            Some((status, body)) => reply(&mut stream, status, &body),
            None => unanswered.push(stream),
        }
    }
}

fn head(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut got, mut byte) = (Vec::new(), [0]);
    while !got.ends_with(b"\r\n\r\n") && matches!(stream.read(&mut byte), Ok(1)) {
        got.push(byte[0]);
    }
    String::from_utf8_lossy(&got).into_owned()
}

fn reply(stream: &mut TcpStream, status: u16, body: &str) {
    let head = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Location: /elsewhere\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.shutdown(Shutdown::Write);
}
