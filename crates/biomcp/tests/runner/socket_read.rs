//! Exercise the retry used by the shared socket helpers.
pub(crate) use biomcp_test_support::socket::read;

tool_only! {
pub(crate) fn proof() -> Result<(), String> {
    use biomcp_test_support::socket::retry;
    use std::io;
    let mut attempts = [Err(io::ErrorKind::Interrupted.into()), Ok(0)].into_iter();
    let result = retry(|| attempts.next().unwrap_or_else(|| Err(io::Error::other("extra read"))));
    if result.map_err(|e| e.to_string())? != 0 || attempts.next().is_some() {
        return Err("interrupted read did not continue to EOF".into());
    }
    for kind in [
        io::ErrorKind::TimedOut,
        io::ErrorKind::WouldBlock,
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::BrokenPipe,
    ] {
        let mut error = Some(io::Error::from(kind));
        if retry(|| error.take().map_or(Ok(()), Err)).err().map(|e| e.kind()) != Some(kind) {
            return Err(format!("read did not preserve {kind:?}"));
        }
    }
    expired_read().map_err(|e| e.to_string())
}

fn expired_read() -> std::io::Result<()> {
    use biomcp_test_support::socket::receive;
    use std::{io, net::{TcpListener, TcpStream}};
    use std::time::Duration;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let socket = TcpStream::connect(listener.local_addr()?)?;
    socket.set_read_timeout(Some(Duration::from_millis(10)))?;
    let original = socket.read_timeout()?;
    let mut calls = 0;
    let result = receive(&socket, |_| {
        calls += 1;
        if calls == 1 {
            std::thread::sleep(original.unwrap_or_default());
            Err(io::ErrorKind::Interrupted.into())
        } else {
            Ok(0)
        }
    });
    if result.err().map(|e| e.kind()) != Some(io::ErrorKind::TimedOut)
        || socket.read_timeout()? != original
    {
        return Err(io::Error::other("signal restarted an expired read or changed the timeout"));
    }
    Ok(())
}
}
