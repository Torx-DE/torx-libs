//! Client: connect and send one request per call (torxctl usage pattern).

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use crate::protocol::{Request, Response};

pub struct Client {
    stream: UnixStream,
}

impl Client {
    pub fn connect(path: &Path) -> std::io::Result<Client> {
        Ok(Client { stream: UnixStream::connect(path)? })
    }

    /// Connect via the default socket path.
    pub fn connect_default() -> std::io::Result<Client> {
        Self::connect(&crate::socket::socket_path())
    }

    /// Send one request, read one response.
    pub fn request(&mut self, req: Request) -> std::io::Result<Response> {
        let line = req.to_json().to_jsonc();
        writeln!(self.stream, "{line}")?;
        self.stream.flush()?;
        let mut reader = BufReader::new(self.stream.try_clone()?);
        let mut resp_line = String::new();
        let n = reader.read_line(&mut resp_line)?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "compositor closed the connection",
            ));
        }
        let v = torx_config::jsonc::parse(resp_line.trim()).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
        })?;
        Response::from_json(&v).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "unparseable response")
        })
    }
}
