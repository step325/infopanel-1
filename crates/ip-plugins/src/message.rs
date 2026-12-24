//! JSON-RPC 2.0 messages, with the members in the order StreamJsonRpc writes them.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::Result;

const VERSION: &str = "2.0";

/// Code of an unknown method.
const METHOD_NOT_FOUND: i64 = -32601;

/// Any incoming message: with a method it is a notification or, with an id too, a request;
/// without one it is an answer.
#[derive(Deserialize)]
pub(crate) struct Envelope<'a> {
    #[serde(borrow, default)]
    pub(crate) id: Option<&'a RawValue>,
    #[serde(default)]
    pub(crate) method: Option<String>,
    #[serde(borrow, default)]
    pub(crate) params: Option<&'a RawValue>,
    #[serde(borrow, default)]
    pub(crate) result: Option<&'a RawValue>,
    #[serde(default)]
    pub(crate) error: Option<Failure>,
}

/// The `error` member of an answer; its `data` is not read.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Failure {
    pub(crate) code: i64,
    #[serde(default)]
    pub(crate) message: String,
}

#[derive(Serialize)]
struct Request<'a, P> {
    jsonrpc: &'static str,
    id: i64,
    method: &'a str,
    params: P,
}

#[derive(Serialize)]
struct Accepted<'a> {
    jsonrpc: &'static str,
    id: &'a RawValue,
    result: (),
}

#[derive(Serialize)]
struct Refused<'a> {
    jsonrpc: &'static str,
    id: &'a RawValue,
    error: Failure,
}

/// A call of a method of the host, its arguments by position.
pub(crate) fn request(id: i64, method: &str, params: impl Serialize) -> Result<Vec<u8>> {
    let request = Request {
        jsonrpc: VERSION,
        id,
        method,
        params,
    };
    Ok(serde_json::to_vec(&request)?)
}

/// The empty answer to a callback that arrived as a request.
pub(crate) fn accepted(id: &RawValue) -> Result<Vec<u8>> {
    let answer = Accepted {
        jsonrpc: VERSION,
        id,
        result: (),
    };
    Ok(serde_json::to_vec(&answer)?)
}

/// The answer to a request of a method that does not exist.
pub(crate) fn unknown_method(id: &RawValue) -> Result<Vec<u8>> {
    let error = Failure {
        code: METHOD_NOT_FOUND,
        message: "Method not found".to_owned(),
    };
    let answer = Refused {
        jsonrpc: VERSION,
        id,
        error,
    };
    Ok(serde_json::to_vec(&answer)?)
}
