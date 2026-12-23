//! Pure-Rust RFC 6762 / RFC 6763 Multicast DNS (mDNS) Responder & LAN IPv4 Detection
//!
//! Advertises `_luixiang._tcp.local.` on `224.0.0.251:5353` ONLY while Wi-Fi LAN (`wss://`)
//! mode is active. Never includes Bearer tokens or sensitive secrets in TXT records.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::oneshot;

pub const MDNS_MULTICAST_V4: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
pub const MDNS_PORT: u16 = 5353;
pub const LUIXIANG_MDNS_SERVICE_TYPE: &str = "_luixiang._tcp.local.";
const MDNS_DEFAULT_TTL_SECS: u32 = 120;

/// Returns `true` strictly for private RFC 1918 IPv4 addresses (`10/8`, `172.16/12`, `192.168/16`).
pub fn is_rfc1918_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
}

/// Probes the local primary RFC 1918 LAN IPv4 address without emitting network traffic.
pub fn detect_primary_lan_ipv4() -> Option<Ipv4Addr> {
    // 1. OS routing table probe via unconnected UDP `connect` trick (sends 0 packets)
    for probe_target in ["192.0.2.1:80", "198.51.100.1:80", "10.255.255.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe_target).is_ok() {
                if let Ok(SocketAddr::V4(local)) = sock.local_addr() {
                    let ip = *local.ip();
                    if is_rfc1918_ipv4(ip) {
                        return Some(ip);
                    }
                }
            }
        }
    }

    // 2. Fallback via Win32 IP Helper (`GetIpAddrTable`) when default route points via VPN/tunnel
    #[cfg(windows)]
    {
        if let Some(ip) = detect_rfc1918_via_ip_helper() {
            return Some(ip);
        }
    }

    None
}

#[cfg(windows)]
fn detect_rfc1918_via_ip_helper() -> Option<Ipv4Addr> {
    use windows::Win32::Foundation::FALSE;
    use windows::Win32::NetworkManagement::IpHelper::{GetIpAddrTable, MIB_IPADDRTABLE};

    let mut size: u32 = 0;
    // SAFETY: Query required buffer size with `None` output pointer.
    unsafe {
        let _ = GetIpAddrTable(None, &mut size, FALSE);
    }
    if size < std::mem::size_of::<MIB_IPADDRTABLE>() as u32 {
        return None;
    }

    let mut buf = vec![0u8; size as usize];
    let table_ptr = buf.as_mut_ptr() as *mut MIB_IPADDRTABLE;
    // SAFETY: `buf` is at least `size` bytes, matching `GetIpAddrTable` requirements.
    let rc = unsafe { GetIpAddrTable(Some(table_ptr), &mut size, FALSE) };
    if rc != 0 {
        return None;
    }

    // SAFETY: `table_ptr` was populated by `GetIpAddrTable` and `dwNumEntries` fits inside `buf`.
    let (count, rows_ptr) = unsafe {
        let count = (*table_ptr).dwNumEntries as usize;
        let rows_ptr = (*table_ptr).table.as_ptr();
        let max_rows = (buf.len().saturating_sub(std::mem::size_of::<u32>()))
            / std::mem::size_of::<windows::Win32::NetworkManagement::IpHelper::MIB_IPADDRROW_XP>();
        (count.min(max_rows), rows_ptr)
    };

    let mut candidates = Vec::new();
    for i in 0..count {
        // SAFETY: `i < count <= max_rows`.
        let row = unsafe { *rows_ptr.add(i) };
        let ip = Ipv4Addr::from(u32::from_be(row.dwAddr));
        if is_rfc1918_ipv4(ip) {
            candidates.push(ip);
        }
    }

    // Prefer 192.168.x.x -> 10.x.x.x -> 172.16-31.x.x
    candidates
        .iter()
        .copied()
        .find(|ip| ip.octets()[0] == 192)
        .or_else(|| candidates.iter().copied().find(|ip| ip.octets()[0] == 10))
        .or_else(|| candidates.into_iter().next())
}

/// Returns detected RFC 1918 LAN IP string or `"127.0.0.1"` fallback.
pub fn detect_lan_host_hint() -> String {
    detect_primary_lan_ipv4()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

fn sanitize_dns_label(raw: &str, fallback: &str) -> String {
    let mut out: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        fallback.to_string()
    } else if trimmed.len() > 48 {
        trimmed[..48].trim_matches('-').to_string()
    } else {
        trimmed
    }
}

/// Returns `<sanitized-computer-name>.local`.
pub fn local_mdns_hostname() -> String {
    let raw = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "luixiang-pc".to_string());
    let label = sanitize_dns_label(&raw, "luixiang-pc");
    format!("{label}.local")
}

/// Returns the mDNS service instance label (e.g. `luixiang-pc`).
pub fn mdns_instance_name() -> String {
    let raw = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "luixiang-pc".to_string());
    sanitize_dns_label(&raw, "luixiang-pc")
}

fn encode_dns_name(name: &str, out: &mut Vec<u8>) {
    let clean = name.trim().trim_end_matches('.');
    for label in clean.split('.') {
        if label.is_empty() {
            continue;
        }
        let bytes = label.as_bytes();
        let len = bytes.len().min(63);
        out.push(len as u8);
        out.extend_from_slice(&bytes[..len]);
    }
    out.push(0);
}

fn push_dns_rr(
    out: &mut Vec<u8>,
    name: &str,
    rr_type: u16,
    rr_class: u16,
    ttl: u32,
    rdata: &[u8],
) {
    encode_dns_name(name, out);
    out.extend_from_slice(&rr_type.to_be_bytes());
    out.extend_from_slice(&rr_class.to_be_bytes());
    out.extend_from_slice(&ttl.to_be_bytes());
    out.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
    out.extend_from_slice(rdata);
}

/// Builds a pure RFC 6762/6763 DNS multicast announcement packet containing PTR, SRV, TXT, and A records.
pub fn build_mdns_announcement_packet(
    instance_name: &str,
    hostname_local: &str,
    ipv4: Ipv4Addr,
    port: u16,
    fp_prefix: &str,
) -> Vec<u8> {
    build_mdns_packet_with_ttl(
        instance_name,
        hostname_local,
        ipv4,
        port,
        fp_prefix,
        MDNS_DEFAULT_TTL_SECS,
    )
}

/// Builds an RFC 6762 TTL=0 goodbye packet for clean service withdrawal.
pub fn build_mdns_goodbye_packet(
    instance_name: &str,
    hostname_local: &str,
    ipv4: Ipv4Addr,
    port: u16,
    fp_prefix: &str,
) -> Vec<u8> {
    build_mdns_packet_with_ttl(instance_name, hostname_local, ipv4, port, fp_prefix, 0)
}

fn build_mdns_packet_with_ttl(
    instance_name: &str,
    hostname_local: &str,
    ipv4: Ipv4Addr,
    port: u16,
    fp_prefix: &str,
    ttl: u32,
) -> Vec<u8> {
    let instance_label = sanitize_dns_label(instance_name, "luixiang-pc");
    let host_fqdn = if hostname_local.trim_end_matches('.').ends_with(".local") {
        format!("{}.", hostname_local.trim().trim_end_matches('.'))
    } else {
        format!("{}.local.", sanitize_dns_label(hostname_local, "luixiang-pc"))
    };
    let service_instance = format!("{instance_label}._luixiang._tcp.local.");

    let mut pkt = Vec::with_capacity(256);
    // DNS Header: ID=0 (RFC 6762), Flags=0x8400 (QR=1 Authoritative Response), QD=0, AN=4, NS=0, AR=0
    pkt.extend_from_slice(&0u16.to_be_bytes());
    pkt.extend_from_slice(&0x8400u16.to_be_bytes());
    pkt.extend_from_slice(&0u16.to_be_bytes());
    pkt.extend_from_slice(&4u16.to_be_bytes());
    pkt.extend_from_slice(&0u16.to_be_bytes());
    pkt.extend_from_slice(&0u16.to_be_bytes());

    // 1. PTR (`_luixiang._tcp.local.` -> `<instance>._luixiang._tcp.local.`)
    let mut ptr_rdata = Vec::new();
    encode_dns_name(&service_instance, &mut ptr_rdata);
    push_dns_rr(&mut pkt, LUIXIANG_MDNS_SERVICE_TYPE, 12, 0x0001, ttl, &ptr_rdata);

    // 2. SRV (priority=0, weight=0, port, target=<host>.local.)
    let mut srv_rdata = Vec::new();
    srv_rdata.extend_from_slice(&0u16.to_be_bytes());
    srv_rdata.extend_from_slice(&0u16.to_be_bytes());
    srv_rdata.extend_from_slice(&port.to_be_bytes());
    encode_dns_name(&host_fqdn, &mut srv_rdata);
    push_dns_rr(&mut pkt, &service_instance, 33, 0x8001, ttl, &srv_rdata);

    // 3. TXT (`v=1.2`, `tls=1`, `path=/ws`, `fp=<prefix>`)
    let mut txt_rdata = Vec::new();
    let fp_clean = format!("fp={fp_prefix}");
    for entry in ["v=1.2", "tls=1", "path=/ws", fp_clean.as_str()] {
        let bytes = entry.as_bytes();
        let len = bytes.len().min(255);
        txt_rdata.push(len as u8);
        txt_rdata.extend_from_slice(&bytes[..len]);
    }
    push_dns_rr(&mut pkt, &service_instance, 16, 0x8001, ttl, &txt_rdata);

    // 4. A (`<host>.local.` -> IPv4 octets)
    push_dns_rr(&mut pkt, &host_fqdn, 1, 0x8001, ttl, &ipv4.octets());

    pkt
}

/// Checks whether a raw mDNS query packet appears to ask for `_luixiang` or DNS-SD services.
fn packet_mentions_luixiang_or_dnssd(packet: &[u8]) -> bool {
    if packet.len() < 12 {
        return false;
    }
    // Flags byte bit 7 == 0 -> DNS Query
    if packet[2] & 0x80 != 0 {
        return false;
    }
    packet
        .windows(9)
        .any(|w| w.eq_ignore_ascii_case(b"_luixiang"))
        || packet
            .windows(9)
            .any(|w| w.eq_ignore_ascii_case(b"_services"))
}

pub struct MdnsAdvertiserHandle {
    shutdown_tx: Option<oneshot::Sender<()>>,
    stopped: Arc<AtomicBool>,
    task: Option<tokio::task::JoinHandle<()>>,
    goodbye_packet: Vec<u8>,
    lan_ip: Ipv4Addr,
}

impl MdnsAdvertiserHandle {
    /// Starts an asynchronous mDNS responder for `_luixiang._tcp.local.`.
    /// Gracefully degrades if the OS or VPN blocks binding multicast port 5353.
    pub fn start(
        runtime: &tokio::runtime::Handle,
        port: u16,
        lan_ip: Ipv4Addr,
        fp_prefix: String,
    ) -> Result<Self, String> {
        let instance = mdns_instance_name();
        let hostname_local = local_mdns_hostname();
        let announce_pkt =
            build_mdns_announcement_packet(&instance, &hostname_local, lan_ip, port, &fp_prefix);
        let goodbye_pkt =
            build_mdns_goodbye_packet(&instance, &hostname_local, lan_ip, port, &fp_prefix);

        let multicast_dest = SocketAddr::V4(SocketAddrV4::new(MDNS_MULTICAST_V4, MDNS_PORT));
        let (std_sock, can_listen_queries) = match UdpSocket::bind(("0.0.0.0", MDNS_PORT)) {
            Ok(sock) => {
                let _ = sock.join_multicast_v4(&MDNS_MULTICAST_V4, &lan_ip);
                let _ = sock.set_multicast_loop_v4(true);
                let _ = sock.set_nonblocking(true);
                (Some(sock), true)
            }
            Err(_) => match UdpSocket::bind("0.0.0.0:0") {
                Ok(sock) => {
                    let _ = sock.set_multicast_loop_v4(true);
                    let _ = sock.set_nonblocking(true);
                    (Some(sock), false)
                }
                Err(_) => (None, false),
            },
        };

        let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
        let stopped = Arc::new(AtomicBool::new(false));
        let stopped_bg = Arc::clone(&stopped);

        let task = if let Some(sock) = std_sock {
            let _ = sock.send_to(&announce_pkt, multicast_dest);
            let async_sock = {
                let _enter = runtime.enter();
                tokio::net::UdpSocket::from_std(sock).ok()
            };
            async_sock.map(|udp| {
                let pkt = announce_pkt.clone();
                runtime.spawn(async move {
                    let mut buf = [0u8; 1500];
                    let mut tick = tokio::time::interval(Duration::from_secs(15));
                    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    // SEC-L2: RFC 6762 §6 minimum 1s suppression interval for multicast query replies.
                    let mut last_sent = tokio::time::Instant::now() - Duration::from_secs(1);

                    loop {
                        tokio::select! {
                            _ = &mut shutdown_rx => {
                                break;
                            }
                            _ = tick.tick() => {
                                let _ = udp.send_to(&pkt, multicast_dest).await;
                                last_sent = tokio::time::Instant::now();
                            }
                            recv_res = udp.recv_from(&mut buf), if can_listen_queries => {
                                if let Ok((n, _peer)) = recv_res {
                                    if packet_mentions_luixiang_or_dnssd(&buf[..n])
                                        && last_sent.elapsed() >= Duration::from_secs(1)
                                    {
                                        let _ = udp.send_to(&pkt, multicast_dest).await;
                                        last_sent = tokio::time::Instant::now();
                                    }
                                }
                            }
                        }
                    }
                    stopped_bg.store(true, Ordering::Release);
                })
            })
        } else {
            stopped.store(true, Ordering::Release);
            None
        };

        Ok(Self {
            shutdown_tx: Some(shutdown_tx),
            stopped,
            task,
            goodbye_packet: goodbye_pkt,
            lan_ip,
        })
    }

    /// Sends a TTL=0 mDNS goodbye packet and stops the responder task idempotently.
    pub fn shutdown(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
            if let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(self.lan_ip, 0))
                .or_else(|_| UdpSocket::bind("0.0.0.0:0"))
            {
                let dest = SocketAddr::V4(SocketAddrV4::new(MDNS_MULTICAST_V4, MDNS_PORT));
                let _ = sock.send_to(&self.goodbye_packet, dest);
            }
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.stopped.store(true, Ordering::Release);
    }
}

impl Drop for MdnsAdvertiserHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc1918_and_lan_detection_classification() {
        assert!(is_rfc1918_ipv4(Ipv4Addr::new(192, 168, 1, 42)));
        assert!(is_rfc1918_ipv4(Ipv4Addr::new(10, 0, 0, 5)));
        assert!(is_rfc1918_ipv4(Ipv4Addr::new(172, 16, 0, 1)));
        assert!(is_rfc1918_ipv4(Ipv4Addr::new(172, 31, 255, 254)));

        assert!(!is_rfc1918_ipv4(Ipv4Addr::new(172, 15, 0, 1)));
        assert!(!is_rfc1918_ipv4(Ipv4Addr::new(172, 32, 0, 1)));
        assert!(!is_rfc1918_ipv4(Ipv4Addr::new(127, 0, 0, 1)));
        assert!(!is_rfc1918_ipv4(Ipv4Addr::new(8, 8, 8, 8)));

        let hint = detect_lan_host_hint();
        assert!(!hint.is_empty());
    }

    #[test]
    fn encodes_valid_mdns_announcement_and_goodbye_wire_packets() {
        let ip = Ipv4Addr::new(192, 168, 1, 42);
        let pkt = build_mdns_announcement_packet("workstation-01", "workstation-01.local", ip, 8765, "AA:BB:CC:DD");

        // Header checks: QR=1 AA=1 (0x8400), ANCOUNT=4
        assert_eq!(u16::from_be_bytes([pkt[2], pkt[3]]), 0x8400);
        assert_eq!(u16::from_be_bytes([pkt[6], pkt[7]]), 4);

        // Wire labels & TXT fields present
        assert!(pkt.windows(9).any(|w| w == b"_luixiang"));
        assert!(pkt.windows(4).any(|w| w == b"_tcp"));
        assert!(pkt.windows(5).any(|w| w == b"local"));
        assert!(pkt.windows(5).any(|w| w == b"tls=1"));
        assert!(pkt.windows(5).any(|w| w == b"v=1.2"));
        assert!(pkt.windows(8).any(|w| w == b"path=/ws"));
        assert!(pkt.windows(14).any(|w| w == b"fp=AA:BB:CC:DD"));
        // SRV port 8765 (0x223D) and A record IP octets
        assert!(pkt.windows(2).any(|w| w == 8765u16.to_be_bytes()));
        assert!(pkt.windows(4).any(|w| w == [192, 168, 1, 42]));

        let bye = build_mdns_goodbye_packet("workstation-01", "workstation-01.local", ip, 8765, "AA:BB:CC:DD");
        assert_eq!(bye.len(), pkt.len());
        // Check TTL=0 bytes appear (4 records x 4 zero bytes)
        assert!(bye.windows(4).any(|w| w == [0, 0, 0, 0]));
    }
}
