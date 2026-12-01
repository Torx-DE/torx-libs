//! Server: accept loop on the control socket. Runs on a dedicated thread
//! in the compositor; the handler is a shared closure so a hung client
//! never blocks the compositor loop.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::Arc;

use crate::protocol::{Request, Response};

/// The compositor-side handler.
pub type Handler = Arc<dyn Fn(Request) -> Response + Send + Sync>;

/// Bind the control socket, replacing a stale one.
pub fn bind(path: &Path) -> std::io::Result<UnixListener> {
    if path.exists() {
        // Only replace if something else isn't actively listening: a
        // connect probe fails → stale socket → remove.
        if UnixStream::connect(path).is_ok() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AddrInUse,
                "another torx compositor is listening",
            ));
        }
        std::fs::remove_file(path).ok();
    }
    UnixListener::bind(path)
}

/// Serve until the listener errors. `quit_flag` is checked per connection;
/// the handler may set it (via Quit) to stop the loop.
pub fn serve(listener: UnixListener, handler: Handler, quit_flag: Arc<std::sync::atomic::AtomicBool>) {
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let handler = handler.clone();
                std::thread::spawn(move || {
                    let _ = handle_connection(stream, handler);
                });
            }
            Err(err) => {
                tracing::warn!("ipc accept error: {err}");
                break;
            }
        }
        if quit_flag.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
    }
}

fn handle_connection(stream: UnixStream, handler: Handler) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(()); // client closed
        }
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let response = match torx_config::jsonc::parse(text) {
            Ok(v) => match Request::from_json(&v) {
                Some(req) => handler(req),
                None => Response::Error("unknown request".into()),
            },
            Err(err) => Response::Error(format!("bad request: {err}")),
        };
        let stream = reader.get_mut();
        writeln!(stream, "{}", response.to_json().to_jsonc())?;
        stream.flush()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn bind_replaces_stale_socket() {
        let dir = std::env::temp_dir().join(format!("torx-ipc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join("test.sock");
        // Create a stale file.
        std::fs::write(&path, b"").unwrap();
        let listener = bind(&path).expect("stale socket replaced");
        drop(listener);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn request_response_round_trip() {
        let dir = std::env::temp_dir().join(format!("torx-ipc2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join("rt.sock");
        let listener = bind(&path).unwrap();
        let quit = Arc::new(AtomicBool::new(false));

        let handler: Handler = Arc::new(|req| match req {
            Request::Ping => Response::Pong,
            _ => Response::Error("nope".into()),
        });
        let server_thread = std::thread::spawn({
            let quit = quit.clone();
            move || serve(listener, handler, quit)
        });

        let mut client = crate::client::Client::connect(&path).expect("client connects");
        let resp = client.request(Request::Ping).expect("response");
        assert_eq!(resp, Response::Pong);

        // Stop the server loop.
        quit.store(true, std::sync::atomic::Ordering::SeqCst);
        // Nudge the accept loop with a final connection.
        drop(crate::client::Client::connect(&path));
        let _ = server_thread.join();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
