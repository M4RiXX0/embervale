//! Transport only. Gameplay never reads sockets or waits for a peer.
pub mod discovery;
use serde::{Serialize, de::DeserializeOwned};
use std::{
    io::{self, ErrorKind, Read, Write},
    net::{SocketAddr, TcpStream},
    sync::mpsc,
    time::{Duration, Instant},
};

pub const VERSION: u16 = 5;
pub const COMMAND_LIMIT: usize = 8192;
pub const STATE_LIMIT: usize = 64 * 1024 * 1024;
const BUDGET: usize = 512 * 1024;
pub const TIMEOUT: Duration = Duration::from_secs(15);

pub struct Link {
    stream: TcpStream,
    incoming: Vec<u8>,
    outgoing: Vec<u8>,
    sent: usize,
    last: Instant,
}
fn invalid() -> io::Error {
    io::Error::from(ErrorKind::InvalidData)
}
// Keep the prefix and payload together while the socket is blocked. Write
// directly into the bounded queue, including for large terrain baselines.
struct Payload<'a> {
    bytes: &'a mut Vec<u8>,
    remaining: usize,
}
impl std::fmt::Write for Payload<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.remaining = self
            .remaining
            .checked_sub(text.len())
            .ok_or(std::fmt::Error)?;
        self.bytes.extend_from_slice(text.as_bytes());
        Ok(())
    }
}
fn encode(queue: &mut Vec<u8>, value: &impl Serialize, limit: usize) -> io::Result<()> {
    let start = queue.len();
    if start > limit {
        return Err(invalid());
    }
    queue.extend_from_slice(&[0; 4]);
    let mut payload = Payload {
        bytes: queue,
        remaining: limit,
    };
    if ron::ser::to_writer(&mut payload, value).is_err() {
        queue.truncate(start);
        return Err(invalid());
    }
    let size = (queue.len() - start - 4) as u32;
    queue[start..start + 4].copy_from_slice(&size.to_be_bytes());
    Ok(())
}
fn decode<T: DeserializeOwned>(bytes: &mut Vec<u8>, limit: usize) -> io::Result<Option<T>> {
    let Some(header) = bytes.first_chunk::<4>() else {
        return Ok(None);
    };
    let len = u32::from_be_bytes(*header) as usize;
    if len == 0 || len > limit {
        return Err(invalid());
    }
    if bytes.len() < len + 4 {
        return Ok(None);
    }
    let value = ron::de::from_bytes(&bytes[4..len + 4]).map_err(io::Error::other)?;
    bytes.drain(..len + 4);
    Ok(Some(value))
}
impl Link {
    pub fn new(stream: TcpStream) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            incoming: Vec::new(),
            outgoing: Vec::new(),
            sent: 0,
            last: Instant::now(),
        })
    }
    pub fn idle(&self) -> bool {
        self.outgoing.is_empty()
    }
    pub fn send(&mut self, data: &impl Serialize, limit: usize) -> io::Result<()> {
        encode(&mut self.outgoing, data, limit)?;
        self.flush()
    }
    pub fn flush(&mut self) -> io::Result<()> {
        let end = (self.sent + BUDGET).min(self.outgoing.len());
        while self.sent < end {
            match self.stream.write(&self.outgoing[self.sent..end]) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => self.sent += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        if self.sent == self.outgoing.len() {
            self.sent = 0;
            self.outgoing.clear();
        }
        Ok(())
    }
    pub fn receive<T: DeserializeOwned>(&mut self, limit: usize) -> io::Result<Option<T>> {
        if self.last.elapsed() > TIMEOUT {
            return Err(ErrorKind::TimedOut.into());
        }
        let mut budget = BUDGET;
        let mut buf = [0; 16384];
        loop {
            if let Some(value) = decode(&mut self.incoming, limit)? {
                self.last = Instant::now();
                return Ok(Some(value));
            }
            if budget == 0 {
                return Ok(None);
            }
            let amount = budget.min(buf.len()).min(limit + 4);
            match self.stream.read(&mut buf[..amount]) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(n) => {
                    self.incoming.extend_from_slice(&buf[..n]);
                    budget -= n;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
                Err(e) => return Err(e),
            }
        }
    }
}

pub fn connect(addr: SocketAddr) -> mpsc::Receiver<io::Result<Link>> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ =
            tx.send(TcpStream::connect_timeout(&addr, Duration::from_secs(3)).and_then(Link::new));
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragmented_and_coalesced_messages_preserve_order() {
        let mut bytes = Vec::new();
        encode(&mut bytes, &"źródło", 64).unwrap();
        for end in 0..bytes.len() {
            let mut prefix = bytes[..end].to_vec();
            assert!(decode::<String>(&mut prefix, 64).unwrap().is_none());
            assert_eq!(prefix, &bytes[..end]);
        }
        encode(&mut bytes, &22u32, 64).unwrap();
        assert_eq!(
            decode::<String>(&mut bytes, 64).unwrap().as_deref(),
            Some("źródło")
        );
        assert_eq!(decode::<u32>(&mut bytes, 64).unwrap(), Some(22));
        assert!(bytes.is_empty());
    }
    #[test]
    fn invalid_lengths_and_malformed_payloads_fail_closed() {
        for n in [0u32, COMMAND_LIMIT as u32 + 1, u32::MAX] {
            assert!(decode::<String>(&mut n.to_be_bytes().to_vec(), COMMAND_LIMIT).is_err());
        }
        let mut queue = vec![0, 0, 0, 1, 255];
        assert!(decode::<String>(&mut queue, 64).is_err());
        let before = queue.clone();
        assert!(encode(&mut queue, &"123456", 6).is_err());
        assert_eq!(before, queue);
    }
}
