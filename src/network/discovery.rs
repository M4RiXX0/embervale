//! Browsers broadcast from ephemeral ports. Only shared worlds listen.
//! A small port range also supports multiple hosts on one machine.
use super::*;
use std::net::{Ipv4Addr, TcpListener, UdpSocket};
const PORTS: std::ops::Range<u16> = 42740..42744;
static QUERY: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("Embervale LAN {VERSION}?"));
static PREFIX: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("Embervale LAN {VERSION}!"));

pub fn local(addr: SocketAddr) -> bool {
    matches!(addr.ip(),std::net::IpAddr::V4(ip) if ip.is_private()||ip.is_link_local()||ip.is_loopback())
}
pub struct Listener {
    socket: UdpSocket,
    pub instance: u64,
    pub tcp: TcpListener,
}
impl Listener {
    pub fn bind() -> io::Result<Self> {
        for port in PORTS {
            if let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))
                && let Ok(tcp) = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
            {
                socket.set_nonblocking(true)?;
                tcp.set_nonblocking(true)?;
                use std::hash::BuildHasher;
                let instance =
                    std::collections::hash_map::RandomState::new().hash_one(Instant::now());
                return Ok(Self {
                    socket,
                    tcp,
                    instance,
                });
            }
        }
        Err(ErrorKind::AddrInUse.into())
    }
    pub fn advertise(&self, title: &str) {
        let mut bytes = [0; 128];
        for _ in 0..16 {
            let Ok((n, addr)) = self.socket.recv_from(&mut bytes) else {
                break;
            };
            if local(addr) && &bytes[..n] == QUERY.as_bytes() {
                let _ = self.socket.send_to(
                    format!("{}{} {title}", *PREFIX, self.instance).as_bytes(),
                    addr,
                );
            }
        }
    }
}
#[derive(Default)]
pub struct Browser {
    socket: Option<UdpSocket>,
    last: Option<Instant>,
    seen: std::collections::BTreeMap<SocketAddr, (String, u64, Instant)>,
}
impl Browser {
    pub fn instance(&self, addr: SocketAddr) -> Option<u64> {
        self.seen.get(&addr).map(|(_, id, _)| *id)
    }
    pub fn poll(&mut self) -> io::Result<Vec<(SocketAddr, String)>> {
        if self.socket.is_none() {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
            socket.set_nonblocking(true)?;
            socket.set_broadcast(true)?;
            self.socket = Some(socket);
        }
        let socket = self.socket.as_ref().unwrap();
        let now = Instant::now();
        if self
            .last
            .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(1))
        {
            self.last = Some(now);
            for port in PORTS {
                let _ = socket.send_to(QUERY.as_bytes(), (Ipv4Addr::BROADCAST, port));
            }
        }
        let mut buf = [0; 512];
        for _ in 0..64 {
            let Ok((n, addr)) = socket.recv_from(&mut buf) else {
                break;
            };
            if local(addr)
                && PORTS.contains(&addr.port())
                && let Ok(msg) = std::str::from_utf8(&buf[..n])
                && let Some((id, title)) = msg
                    .strip_prefix(PREFIX.as_str())
                    .and_then(|s| s.split_once(' '))
                && let Ok(instance) = id.parse()
                && !title.trim().is_empty()
                && title.chars().count() <= 64
                && !title.chars().any(char::is_control)
                && (self.seen.len() < 64 || self.seen.contains_key(&addr))
            {
                self.seen.insert(addr, (title.to_owned(), instance, now));
            }
        }
        self.seen
            .retain(|_, (_, _, t)| now.duration_since(*t) < Duration::from_secs(4));
        Ok(self
            .seen
            .iter()
            .map(|(a, (n, _, _))| (*a, n.clone()))
            .collect())
    }
}
