use std::time::Duration;

/// Bounds that keep a careless or hostile client from using up the program.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Connections served at once; the next one is refused.
    pub max_connections: usize,
    /// Time for a whole request to arrive, and for an idle connection to live.
    pub request_timeout: Duration,
    /// Time for a whole response to leave.
    pub write_timeout: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_connections: 64,
            request_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(30),
        }
    }
}
