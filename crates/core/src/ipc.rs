//! Messages between the `wheelie` command and the daemon. Each message is
//! one line of JSON sent over a Unix socket.

use std::env;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// File name of the socket inside the runtime directory.
const SOCKET_NAME: &str = "wheelie.sock";

/// What the `wheelie` command asks the daemon to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Request {
    /// Open the wheel.
    Show,
    /// Report what the daemon currently knows.
    Status,
    /// Stop the daemon.
    Quit,
}

/// The daemon's answer to a [`Request`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Response {
    /// Done.
    Ok,
    /// The answer to [`Request::Status`].
    Status {
        /// Name of the window backend in use, e.g. `"x11"`.
        backend: String,
        /// App IDs in most-recently-used order.
        apps: Vec<String>,
    },
    /// Something went wrong.
    Error(String),
}

/// Where the daemon's socket lives: `$XDG_RUNTIME_DIR/wheelie.sock`
/// (usually `/run/user/1000/wheelie.sock`), or the temp folder if that
/// variable isn't set.
pub fn socket_path() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join(SOCKET_NAME)
}

/// Turns a message into one line of JSON, ending in `\n`.
pub fn encode<T: Serialize>(message: &T) -> Result<String, serde_json::Error> {
    let mut line = serde_json::to_string(message)?;
    line.push('\n');
    Ok(line)
}

/// Reads a message back from one line of JSON.
pub fn decode<T: DeserializeOwned>(line: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(line.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_survive_a_round_trip() -> Result<(), serde_json::Error> {
        for request in [Request::Show, Request::Status, Request::Quit] {
            let line = encode(&request)?;
            assert_eq!(decode::<Request>(&line)?, request);
        }
        Ok(())
    }

    #[test]
    fn status_survives_a_round_trip() -> Result<(), serde_json::Error> {
        let status = Response::Status {
            backend: "x11".to_string(),
            apps: vec!["firefox".to_string(), "code".to_string()],
        };
        assert_eq!(decode::<Response>(&encode(&status)?)?, status);
        Ok(())
    }

    #[test]
    fn a_message_is_exactly_one_line() -> Result<(), serde_json::Error> {
        let line = encode(&Response::Error("two\nlines".to_string()))?;
        assert!(line.ends_with('\n'));
        assert_eq!(line.matches('\n').count(), 1);
        assert_eq!(encode(&Request::Show)?, "\"Show\"\n");
        Ok(())
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(decode::<Request>("hello").is_err());
        assert!(decode::<Request>("\"Explode\"").is_err());
    }

    #[test]
    fn socket_is_named_wheelie_sock() {
        assert!(socket_path().ends_with("wheelie.sock"));
    }
}
