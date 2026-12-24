//! What the helper writes.

use std::borrow::Cow;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{LibreHardware, LibreSensor};

/// One line of the helper.
#[derive(Debug)]
pub(crate) enum Message {
    Hello(Hello),
    Catalog(List),
    Values(Round),
    Error(Failure),
}

#[derive(Debug, Deserialize)]
pub(crate) struct Hello {
    pub(crate) proto: u32,
    #[serde(default)]
    pub(crate) lhm: String,
    #[serde(default)]
    pub(crate) elevated: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct List {
    #[serde(rename = "gen")]
    pub(crate) generation: u64,
    pub(crate) hw: Vec<LibreHardware>,
    pub(crate) s: Vec<LibreSensor>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Round {
    #[serde(rename = "gen")]
    pub(crate) generation: u64,
    pub(crate) v: Vec<Values>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Failure {
    #[serde(rename = "where")]
    pub(crate) place: String,
    pub(crate) msg: String,
}

impl Message {
    /// `None` for a line that is broken or of an unknown kind.
    ///
    /// The kind is read first and then the whole line: a tagged enum of serde would hold
    /// the numbers as `f64` meanwhile, and rounding twice changes some `f32` by one bit.
    pub(crate) fn parse(line: &str) -> Option<Self> {
        #[derive(Deserialize)]
        struct Tag<'a> {
            #[serde(borrow)]
            t: Cow<'a, str>,
        }

        fn body<T: DeserializeOwned>(line: &str) -> Option<T> {
            serde_json::from_str(line).ok()
        }

        let tag: Tag<'_> = serde_json::from_str(line).ok()?;
        match &*tag.t {
            "hello" => body(line).map(Self::Hello),
            "catalog" => body(line).map(Self::Catalog),
            "values" => body(line).map(Self::Values),
            "error" => body(line).map(Self::Error),
            _ => None,
        }
    }
}

/// `[sensor, value, min, max]`. They are read as `f32`, the type .NET holds them in.
#[derive(Debug, Deserialize)]
pub(crate) struct Values(
    pub(crate) usize,
    pub(crate) Option<f32>,
    pub(crate) Option<f32>,
    pub(crate) Option<f32>,
);
