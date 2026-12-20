//! Commands sent to the running instance over a Unix socket.
//!
//! This is what makes `pekpinne toggle` work, so that the desktop's own
//! keyboard settings can bind a key to it.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Toggle,
    Draw,
    Pass,
    Clear,
    Quit,
}

impl Command {
    fn name(self) -> &'static str {
        match self {
            Command::Toggle => "toggle",
            Command::Draw => "draw",
            Command::Pass => "pass",
            Command::Clear => "clear",
            Command::Quit => "quit",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [
            Command::Toggle,
            Command::Draw,
            Command::Pass,
            Command::Clear,
            Command::Quit,
        ]
        .into_iter()
        .find(|command| command.name() == text.trim())
    }
}

fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    dir.join("pekpinne.sock")
}

/// Sends a command to the running instance. Fails if there is none.
pub fn send(command: Command) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(socket_path())?;
    writeln!(stream, "{}", command.name())
}

/// Starts listening for commands. Call only after [`send`] has failed, which
/// shows that no other instance owns the socket.
pub fn listen() -> std::io::Result<async_channel::Receiver<Command>> {
    let path = socket_path();
    // A socket file left behind by a crashed instance.
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    let (sender, receiver) = async_channel::unbounded();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client that connects and says nothing must not block the rest.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok()
                && let Some(command) = Command::parse(&line)
                && sender.send_blocking(command).is_err()
            {
                break;
            }
        }
    });
    Ok(receiver)
}

/// Removes the socket file when the program exits.
pub fn cleanup() {
    let _ = std::fs::remove_file(socket_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_survives_a_round_trip() {
        for command in [
            Command::Toggle,
            Command::Draw,
            Command::Pass,
            Command::Clear,
            Command::Quit,
        ] {
            assert_eq!(Command::parse(command.name()), Some(command));
        }
        assert_eq!(Command::parse("toggle\n"), Some(Command::Toggle));
        assert_eq!(Command::parse("nonsense"), None);
    }
}
