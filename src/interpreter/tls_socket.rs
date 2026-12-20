//! Socket I/O during a bounded server TLS handshake.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

struct Handshake {
    deadline: Instant,
    read_timeout: Option<Duration>,
    write_timeout: Option<Duration>,
}

/// The TCP transport owned by an OpenSSL stream.
pub struct TlsSocket {
    socket: TcpStream,
    handshake: Option<Handshake>,
}

impl TlsSocket {
    pub(crate) fn new(socket: TcpStream) -> Self {
        Self { socket, handshake: None }
    }

    pub(crate) fn for_handshake(socket: TcpStream, deadline: Instant) -> io::Result<Self> {
        let handshake = Handshake {
            deadline,
            read_timeout: socket.read_timeout()?,
            write_timeout: socket.write_timeout()?,
        };
        Ok(Self { socket, handshake: Some(handshake) })
    }

    pub(crate) fn finish_handshake(&mut self) -> io::Result<()> {
        if let Some(handshake) = self.handshake.take() {
            self.socket.set_read_timeout(handshake.read_timeout)?;
            self.socket.set_write_timeout(handshake.write_timeout)?;
        }
        Ok(())
    }

    pub(crate) fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.socket.shutdown(how)
    }
}

fn next_timeout(deadline: Instant, configured: Option<Duration>) -> io::Result<Duration> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    Ok(configured.map_or(remaining, |timeout| timeout.min(remaining)))
}

impl Read for TlsSocket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(handshake) = &self.handshake {
            self.socket.set_read_timeout(Some(next_timeout(
                handshake.deadline,
                handshake.read_timeout,
            )?))?;
        }
        self.socket.read(buf)
    }
}

impl Write for TlsSocket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Some(handshake) = &self.handshake {
            self.socket.set_write_timeout(Some(next_timeout(
                handshake.deadline,
                handshake.write_timeout,
            )?))?;
        }
        self.socket.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_socket_timeouts_after_handshake_io() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (socket, _) = listener.accept().unwrap();
        socket.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let original = socket.read_timeout().unwrap();
        // Query the exact socket used for I/O. Duplicates need not expose
        // the same socket-option state across operating systems.
        let mut transport =
            TlsSocket::for_handshake(socket, Instant::now() + Duration::from_secs(4)).unwrap();

        peer.write_all(b"x").unwrap();
        transport.read_exact(&mut [0]).unwrap();
        assert!(transport.socket.read_timeout().unwrap().unwrap() < original.unwrap());
        transport.write_all(b"x").unwrap();
        assert!(transport.socket.write_timeout().unwrap().is_some());

        transport.finish_handshake().unwrap();
        assert_eq!(transport.socket.read_timeout().unwrap(), original);
        assert_eq!(transport.socket.write_timeout().unwrap(), None);
    }

    #[test]
    fn expired_handshake_stops_io_and_preserves_original_timeouts() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (socket, _) = listener.accept().unwrap();
        socket.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
        let write_timeout = socket.write_timeout().unwrap();
        let mut transport = TlsSocket::for_handshake(socket, Instant::now()).unwrap();
        peer.write_all(b"x").unwrap();
        assert_eq!(transport.read(&mut [0]).unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert_eq!(transport.write(b"y").unwrap_err().kind(), io::ErrorKind::TimedOut);
        transport.finish_handshake().unwrap();
        transport.finish_handshake().unwrap();
        assert_eq!(transport.socket.read_timeout().unwrap(), None);
        assert_eq!(transport.socket.write_timeout().unwrap(), write_timeout);
        let mut msg = [0];
        transport.read_exact(&mut msg).unwrap();
        assert_eq!(&msg, b"x");
    }

    #[test]
    fn deadline_caps_and_preserves_shorter_timeouts() {
        let deadline = Instant::now() + Duration::from_secs(10);
        let configured = Duration::from_millis(100);
        assert_eq!(next_timeout(deadline, Some(configured)).unwrap(), configured);
        assert!(next_timeout(deadline, None).unwrap() <= Duration::from_secs(10));
        assert_eq!(next_timeout(Instant::now(), None).unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
