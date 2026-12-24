//! A source of profiles under the control of the test, and a bare HTTP client.

// Each test program uses a part of this.
#![allow(dead_code, unused_imports, clippy::unwrap_used)]

mod client;
mod source;

pub use client::{Answer, Client, get, request};
pub use source::{Jpeg, Source, frame, start, start_with};
