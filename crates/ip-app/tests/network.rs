//! Web images, from a server of this test.

#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use ip_app::network::HttpImages;
use ip_render::{Network, USER_AGENT};

/// Answers one request with `status` and `body`, and hands back what was asked.
fn serve(status: &'static str, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/a.png", listener.local_addr().unwrap());
    let asked = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; 2048];
        let read = stream.read(&mut request).unwrap();
        let answer = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(answer.as_bytes()).unwrap();
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    (url, asked)
}

#[test]
fn a_successful_answer_gives_its_body_and_asks_as_the_original_does() {
    let (url, asked) = serve("200 OK", "picture");
    assert_eq!(HttpImages::new().get(&url).unwrap(), b"picture");
    let request = asked.join().unwrap();
    assert!(request.contains(USER_AGENT), "{request}");
}

#[test]
fn an_error_status_is_an_error() {
    let (url, asked) = serve("404 Not Found", "nothing here");
    assert!(HttpImages::new().get(&url).is_err());
    asked.join().unwrap();
}

#[test]
fn a_body_over_the_limit_is_an_error() {
    let (url, asked) = serve("200 OK", "0123456789");
    assert!(HttpImages::with_limit(4).get(&url).is_err());
    asked.join().unwrap();
}
