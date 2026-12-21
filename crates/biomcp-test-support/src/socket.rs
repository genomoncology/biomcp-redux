//! Retry individual fixture I/O attempts without replaying any transferred bytes.
use std::{
    io::{self, Read},
    net::{TcpListener, TcpStream},
    time::Instant,
};

/// Retry only an interrupted operation. Timed attempts must check their remaining budget.
pub fn retry<T>(mut attempt: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    loop {
        match attempt() {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => return result,
        }
    }
}

/// Accept successive fixture connections across signal interruptions.
pub fn incoming(listener: &TcpListener) -> impl Iterator<Item = io::Result<TcpStream>> {
    std::iter::repeat_with(|| retry(|| listener.accept()).map(|(stream, _)| stream))
}

/// A kernel receive timeout starts over on every syscall. Shorten it only
/// after a signal, and restore it for the next independent read.
pub fn receive(
    socket: &TcpStream,
    mut attempt: impl FnMut(&TcpStream) -> io::Result<usize>,
) -> io::Result<usize> {
    let mut attempt = || attempt(socket);
    let start = Instant::now();
    match attempt() {
        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
        result => return result,
    }
    let Some(limit) = socket.read_timeout()? else {
        return retry(attempt);
    };
    let result = retry(|| {
        let remaining = limit.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        socket.set_read_timeout(Some(remaining))?;
        attempt()
    });
    socket.set_read_timeout(Some(limit))?;
    result
}

/// Read once within the configured socket timeout.
pub fn read(socket: &mut TcpStream, buffer: &mut [u8]) -> io::Result<usize> {
    receive(socket, |mut stream| stream.read(buffer))
}

/// Inspect the next bytes without consuming them or extending the timeout.
pub fn peek(socket: &TcpStream, buffer: &mut [u8]) -> io::Result<usize> {
    receive(socket, |stream| stream.peek(buffer))
}
