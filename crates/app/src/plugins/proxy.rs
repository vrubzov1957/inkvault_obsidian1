//! The proxy the host dials a plugin's declared network origin through.
//!
//! A reader who cannot reach a TTS endpoint directly — a filtered region, a corporate network, a
//! local sing-box — has one lever: an address they type into the Read Aloud settings. Everything
//! that turns that string into a connection lives here, so the two transports (HTTP through `curl`,
//! WebSocket through `tungstenite`) cannot disagree about what a valid address is or about how the
//! tunnel is opened.
//!
//! # A wrong address is not an error
//!
//! Nothing here fails a request. An empty field means "go direct"; a field that is not a usable
//! address *also* means "go direct", and the only place the mistake surfaces is the settings row's
//! hint — see [`ProxyState::hint`]. A reader who mistypes a port must not lose their read-aloud
//! session to it, and a synthesis failure is a terrible way to learn about a typo.
//!
//! # What is deliberately not supported
//!
//! Only `socks5`, `socks5h` and `http` are accepted, because those are the three tunnels
//! [`connect_through`] implements and the three `curl` is handed. `curl` also understands
//! `socks4`, `socks4a` and an `https` proxy, but a setting that works for the HTTP providers and
//! silently does not for the Edge WebSocket provider would be worse than one that is refused up
//! front, in the hint, in the reader's own words.

use std::{
    io::{Error, ErrorKind, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

/// How long a proxy handshake may take before it is abandoned.
///
/// The connect timeout the TTS host already applies covers the TCP connect; this bounds the
/// *protocol* exchange that follows it, which a wedged proxy would otherwise hold open for as long
/// as the provider timeout allows.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

/// The largest reply [`read_http_connect_response`] will read before giving up on a `\r\n\r\n`.
const MAX_CONNECT_RESPONSE_BYTES: usize = 8 * 1024;

/// Which tunnel to open, and whether the *target*'s name is resolved here or by the proxy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tunnel {
    /// SOCKS5 with the target resolved on this machine — `socks5://`.
    Socks5LocalDns,
    /// SOCKS5 with the target resolved by the proxy — `socks5h://`. The safer of the two for a
    /// blocked or filtered destination: a name resolved locally can resolve differently from the
    /// same name resolved at the proxy's exit.
    Socks5RemoteDns,
    /// An HTTP `CONNECT` tunnel — `http://`.
    HttpConnect,
}

/// A usable proxy address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proxy {
    tunnel: Tunnel,
    host: String,
    port: u16,
}

impl Proxy {
    /// The value `curl --proxy` is given.
    ///
    /// The scheme is the one the reader's address named, so `curl` resolves the destination the
    /// same way [`connect_through`] does.
    #[must_use]
    pub fn curl_url(&self) -> String {
        format!("{}://{}", self.scheme(), self.authority())
    }

    /// The scheme this proxy's address is written with.
    #[must_use]
    pub fn scheme(&self) -> &'static str {
        match self.tunnel {
            Tunnel::Socks5LocalDns => "socks5",
            Tunnel::Socks5RemoteDns => "socks5h",
            Tunnel::HttpConnect => "http",
        }
    }

    /// `host:port`, with an IPv6 host bracketed so the colon in it stays unambiguous.
    #[must_use]
    pub fn authority(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// What the settings row names the proxy as, once it is known to be usable.
    #[must_use]
    pub fn summary(&self) -> String {
        format!("{}://{}", self.scheme(), self.authority())
    }
}

/// What the reader's address resolved to.
///
/// The two "go direct" answers are separate variants rather than one `None`, because the settings
/// row has to say *why* nothing is being used, and "you left it empty" and "that is not an
/// address" are different sentences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProxyState {
    /// The field is empty. Every request goes straight out.
    Unset,
    /// The field has something in it, but not an address this host can dial. Every request goes
    /// straight out; `reason` is shown to the reader.
    Invalid { reason: String },
    /// A usable address.
    Ready(Proxy),
}

impl ProxyState {
    /// The address to dial, or `None` for a direct connection.
    #[must_use]
    pub fn configured(&self) -> Option<&Proxy> {
        match self {
            Self::Ready(proxy) => Some(proxy),
            Self::Unset | Self::Invalid { .. } => None,
        }
    }

    /// The line the settings row prints under the address, and whether it is a warning.
    ///
    /// The wording lives here rather than in the settings panel so that "what the reader is told"
    /// is a property of the resolution and can be tested without a window.
    #[must_use]
    pub fn hint(&self) -> ProxyHint {
        match self {
            Self::Unset => ProxyHint {
                text: "No proxy address, so requests go directly to the provider. Enter \
                       socks5h://host:port to route them through one."
                    .to_owned(),
                warning: false,
            },
            Self::Invalid { reason } => ProxyHint {
                text: format!(
                    "Not a usable proxy address ({reason}), so requests go directly to the provider."
                ),
                warning: true,
            },
            Self::Ready(proxy) => ProxyHint {
                text: format!(
                    "Requests go through {}. A proxy that cannot be reached fails the request rather \
                     than falling back to a direct connection.",
                    proxy.summary()
                ),
                warning: false,
            },
        }
    }
}

/// One settings-row hint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProxyHint {
    pub text: String,
    /// `true` draws it in the warning colour. A proxy that is merely configured is not a warning.
    pub warning: bool,
}

/// Read the reader's address into a state the host can act on.
///
/// A bare `host:port` is accepted as `socks5h://host:port`: the setting exists to reach a SOCKS
/// proxy, remote DNS is the form that works when the destination is the reason a proxy was needed
/// at all, and `127.0.0.1:2080` is what a reader with a local proxy in front of them types.
#[must_use]
pub fn resolve_proxy(raw: &str) -> ProxyState {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ProxyState::Unset;
    }
    match parse_proxy(trimmed) {
        Ok(proxy) => ProxyState::Ready(proxy),
        Err(reason) => ProxyState::Invalid { reason },
    }
}

/// Parse one address, or say why it is not one.
fn parse_proxy(raw: &str) -> Result<Proxy, String> {
    if raw.chars().any(char::is_whitespace) || raw.chars().any(char::is_control) {
        return Err("an address cannot contain spaces".into());
    }
    let (tunnel, rest) = match raw.split_once("://") {
        Some((scheme, rest)) => {
            let tunnel = match scheme.to_ascii_lowercase().as_str() {
                "socks5" => Tunnel::Socks5LocalDns,
                "socks5h" => Tunnel::Socks5RemoteDns,
                "http" => Tunnel::HttpConnect,
                other => {
                    return Err(format!(
                        "`{other}` is not a supported scheme; use socks5, socks5h or http"
                    ));
                }
            };
            (tunnel, rest)
        }
        None => (Tunnel::Socks5RemoteDns, raw),
    };
    let (host, port) = split_authority(rest)?;
    Ok(Proxy { tunnel, host, port })
}

/// Split `host:port`, honouring a bracketed IPv6 host.
fn split_authority(raw: &str) -> Result<(String, u16), String> {
    let (host, port) = if let Some(rest) = raw.strip_prefix('[') {
        let (host, rest) = rest
            .split_once(']')
            .ok_or_else(|| "an IPv6 address must be closed with `]`".to_owned())?;
        let port = rest
            .strip_prefix(':')
            .ok_or_else(|| "a port is missing after the address".to_owned())?;
        (host.to_owned(), port)
    } else {
        let (host, port) = raw
            .rsplit_once(':')
            .ok_or_else(|| "a port is missing; write host:port".to_owned())?;
        (host.to_owned(), port)
    };
    if host.is_empty() {
        return Err("the host is empty".into());
    }
    if host
        .chars()
        .any(|ch| matches!(ch, '/' | '?' | '#' | '@' | '[' | ']'))
    {
        return Err("the host contains a character a host name cannot contain".into());
    }
    let port: u16 = port
        .parse()
        .map_err(|_| format!("`{port}` is not a port number"))?;
    if port == 0 {
        return Err("port 0 is not a port".into());
    }
    Ok((host, port))
}

/// Open a connection to `host:port`, through `proxy` when there is one.
///
/// The caller has already checked the host against the provider's declared origin; this function
/// decides only *how* the socket is opened, never *what* may be reached.
pub fn connect_through(
    proxy: Option<&Proxy>,
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TcpStream, Error> {
    let Some(proxy) = proxy else {
        return connect_direct(host, port, connect_timeout);
    };
    let proxy_addr = resolve_host(&proxy.host, proxy.port)
        .into_iter()
        .next()
        .ok_or_else(|| {
            Error::new(
                ErrorKind::AddrNotAvailable,
                format!("the proxy host `{}` did not resolve", proxy.host),
            )
        })?;
    let mut stream = TcpStream::connect_timeout(&proxy_addr, connect_timeout).map_err(|error| {
        Error::new(
            error.kind(),
            format!(
                "could not reach the proxy at {}: {error}",
                proxy.authority()
            ),
        )
    })?;
    // A WebSocket carries small frames and waits on them, so Nagle's algorithm is pure latency
    // here. `tungstenite`'s own connect path sets this on the socket it opens; the socket is ours
    // now, so the same has to be said explicitly.
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
    stream.set_write_timeout(Some(HANDSHAKE_TIMEOUT))?;
    match proxy.tunnel {
        Tunnel::Socks5LocalDns | Tunnel::Socks5RemoteDns => {
            socks5_handshake(&mut stream, proxy.tunnel, host, port)?
        }
        Tunnel::HttpConnect => http_connect_handshake(&mut stream, host, port)?,
    }
    // The handshake deadline was a deadline for the handshake. Leaving it set would cap every
    // later read, and a long synthesis legitimately pauses between audio frames.
    stream.set_read_timeout(None)?;
    stream.set_write_timeout(None)?;
    Ok(stream)
}

fn connect_direct(host: &str, port: u16, connect_timeout: Duration) -> Result<TcpStream, Error> {
    let mut last = None;
    for addr in resolve_host(host, port) {
        match TcpStream::connect_timeout(&addr, connect_timeout) {
            Ok(stream) => {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| {
        Error::new(
            ErrorKind::AddrNotAvailable,
            format!("`{host}` did not resolve"),
        )
    }))
}

fn resolve_host(host: &str, port: u16) -> Vec<SocketAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return vec![SocketAddr::new(ip, port)];
    }
    (host, port)
        .to_socket_addrs()
        .map(|addrs| addrs.collect())
        .unwrap_or_default()
}

/// The SOCKS5 greeting, then the `CONNECT` request, then the reply.
fn socks5_handshake(
    stream: &mut TcpStream,
    tunnel: Tunnel,
    host: &str,
    port: u16,
) -> Result<(), Error> {
    // Version 5, one method offered: "no authentication required". A proxy that insists on
    // authentication answers 0xFF and is reported rather than guessed at.
    stream.write_all(&[0x05, 0x01, 0x00])?;
    let mut greeting = [0u8; 2];
    stream.read_exact(&mut greeting)?;
    if greeting[0] != 0x05 {
        return Err(protocol_error(format!(
            "the proxy answered SOCKS version {}",
            greeting[0]
        )));
    }
    if greeting[1] != 0x00 {
        return Err(protocol_error(
            "the proxy requires authentication, which InkVault does not send".into(),
        ));
    }

    let mut request = vec![0x05, 0x01, 0x00];
    match tunnel {
        Tunnel::Socks5RemoteDns => {
            let bytes = host.as_bytes();
            if bytes.len() > u8::MAX as usize {
                return Err(protocol_error("the destination name is too long".into()));
            }
            request.push(0x03);
            request.push(bytes.len() as u8);
            request.extend_from_slice(bytes);
        }
        Tunnel::Socks5LocalDns | Tunnel::HttpConnect => {
            let addr = resolve_host(host, port).into_iter().next().ok_or_else(|| {
                Error::new(
                    ErrorKind::AddrNotAvailable,
                    format!("`{host}` did not resolve"),
                )
            })?;
            match addr.ip() {
                IpAddr::V4(ip) => {
                    request.push(0x01);
                    request.extend_from_slice(&ip.octets());
                }
                IpAddr::V6(ip) => {
                    request.push(0x04);
                    request.extend_from_slice(&ip.octets());
                }
            }
        }
    }
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request)?;

    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply)?;
    if reply[1] != 0x00 {
        return Err(protocol_error(format!(
            "the proxy refused the connection: {}",
            socks5_reply_reason(reply[1])
        )));
    }
    // The bound address follows, and it is only skippable if it is read: a proxy that speaks the
    // protocol sends it, and leaving it in the buffer would put it in front of the TLS handshake.
    let mut bound = vec![0u8; socks5_address_length(reply[3])?];
    stream.read_exact(&mut bound)?;
    Ok(())
}

fn socks5_reply_reason(code: u8) -> &'static str {
    match code {
        0x01 => "general failure",
        0x02 => "the ruleset forbids it",
        0x03 => "the network is unreachable",
        0x04 => "the host is unreachable",
        0x05 => "the destination refused it",
        0x06 => "the time-to-live expired",
        0x07 => "the command is not supported",
        0x08 => "the address type is not supported",
        _ => "an unknown reason",
    }
}

/// The length of the bound address that follows a SOCKS5 reply, once its type byte is known.
fn socks5_address_length(address_type: u8) -> Result<usize, Error> {
    match address_type {
        0x01 => Ok(4 + 2),
        0x04 => Ok(16 + 2),
        0x03 => Err(protocol_error(
            "the proxy answered with a name it was not asked for".into(),
        )),
        other => Err(protocol_error(format!(
            "the proxy answered with address type {other}"
        ))),
    }
}

/// An HTTP `CONNECT` tunnel: the request line, the headers, and a 2xx status.
fn http_connect_handshake(stream: &mut TcpStream, host: &str, port: u16) -> Result<(), Error> {
    let authority = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    stream.write_all(
        format!(
            "CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\nProxy-Connection: keep-alive\r\n\r\n"
        )
        .as_bytes(),
    )?;
    let response = read_http_connect_response(stream)?;
    let status = response
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| protocol_error("the proxy sent no HTTP status".into()))?;
    if !(200..300).contains(&status) {
        return Err(protocol_error(format!(
            "the proxy answered HTTP {status} to CONNECT"
        )));
    }
    Ok(())
}

/// Read up to the blank line that ends the `CONNECT` response's headers.
fn read_http_connect_response(stream: &mut TcpStream) -> Result<String, Error> {
    let mut response = Vec::new();
    let mut byte = [0u8; 1];
    while response.len() < MAX_CONNECT_RESPONSE_BYTES {
        if stream.read(&mut byte)? == 0 {
            break;
        }
        response.push(byte[0]);
        if response.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    String::from_utf8(response)
        .map_err(|_| protocol_error("the proxy sent a non-UTF-8 response".into()))
}

fn protocol_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        net::TcpListener,
        thread::{self, JoinHandle},
    };

    /// A stand-in proxy that runs one scripted handshake and hands back every byte it read.
    ///
    /// The tunnel is a wire protocol, so the only honest test of it reads the bytes: a test that
    /// asserted "a stream came back" would pass with the request entirely wrong, which is exactly
    /// the kind of mistake that reaches the reader as a connection reset.
    struct FakeProxy {
        address: SocketAddr,
        handle: JoinHandle<Vec<u8>>,
    }

    impl FakeProxy {
        fn start<F>(script: F) -> Self
        where
            F: FnOnce(&mut TcpStream) -> Vec<u8> + Send + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback listener");
            let address = listener.local_addr().expect("listener address");
            let handle = thread::spawn(move || {
                let (mut socket, _) = listener.accept().expect("accept one connection");
                // A script that waits for bytes the client never sends must fail the test rather
                // than hang the whole suite — which is exactly what a missing timeout did once.
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .expect("set a read timeout on the accepted socket");
                script(&mut socket)
            });
            Self { address, handle }
        }

        fn proxy(&self, tunnel: Tunnel) -> Proxy {
            Proxy {
                tunnel,
                host: self.address.ip().to_string(),
                port: self.address.port(),
            }
        }

        fn bytes(self) -> Vec<u8> {
            self.handle.join().expect("the fake proxy finished")
        }
    }

    /// Serve one SOCKS5 handshake: answer the greeting, then read exactly one request.
    ///
    /// The request is read by length rather than "until it looks done", so a request that is short
    /// is a failure here instead of a shorter assertion.
    fn serve_socks5(socket: &mut TcpStream, request_length: usize) -> Vec<u8> {
        let mut seen = vec![0u8; 3];
        socket.read_exact(&mut seen).expect("read the greeting");
        socket
            .write_all(&[0x05, 0x00])
            .expect("answer the greeting");
        let mut request = vec![0u8; request_length];
        socket.read_exact(&mut request).expect("read the request");
        seen.extend_from_slice(&request);
        seen
    }

    /// Serve one HTTP `CONNECT`: read to the blank line, answer with `status`.
    fn serve_http_connect(socket: &mut TcpStream, status: &'static str) -> Vec<u8> {
        let mut seen = Vec::new();
        let mut byte = [0u8; 1];
        while !seen.ends_with(b"\r\n\r\n") {
            if socket.read(&mut byte).expect("read the request") == 0 {
                break;
            }
            seen.push(byte[0]);
        }
        socket
            .write_all(status.as_bytes())
            .expect("answer the CONNECT");
        seen
    }

    fn ready(raw: &str) -> Proxy {
        match resolve_proxy(raw) {
            ProxyState::Ready(proxy) => proxy,
            other => panic!("{raw} should be usable, got {other:?}"),
        }
    }

    #[test]
    fn an_empty_address_means_direct_and_says_so() {
        for raw in ["", "   ", "\t\n"] {
            let state = resolve_proxy(raw);
            assert_eq!(state, ProxyState::Unset, "{raw:?}");
            assert!(state.configured().is_none());
            let hint = state.hint();
            assert!(!hint.warning, "an empty field is not a warning");
            assert!(
                hint.text.contains("directly"),
                "the hint must say the request goes direct: {}",
                hint.text
            );
        }
    }

    #[test]
    fn an_unusable_address_falls_back_to_direct_and_says_why() {
        // Every one of these is something a reader could plausibly type. None of them may be an
        // error: the answer is a direct connection plus a warning line.
        for (raw, expected) in [
            ("socks5://127.0.0.1", "a port is missing"),
            ("socks5://:1080", "the host is empty"),
            ("socks5://127.0.0.1:0", "port 0 is not a port"),
            ("socks5://127.0.0.1:http", "is not a port number"),
            ("ftp://127.0.0.1:1080", "is not a supported scheme"),
            ("socks4://127.0.0.1:1080", "is not a supported scheme"),
            ("socks5://[::1:1080", "must be closed"),
            ("socks5://host/name:1080", "cannot contain"),
            ("socks5://user@127.0.0.1:1080", "cannot contain"),
            // A trailing slash is refused too, though by the port rule rather than the host one:
            // `1080/` is not a number.
            ("socks5://127.0.0.1:1080/", "is not a port number"),
            ("127.0.0.1:1080 extra", "cannot contain spaces"),
        ] {
            let state = resolve_proxy(raw);
            let ProxyState::Invalid { reason } = &state else {
                panic!("{raw} should be refused, got {state:?}");
            };
            assert!(
                reason.contains(expected),
                "{raw}: reason `{reason}` does not mention `{expected}`"
            );
            assert!(state.configured().is_none(), "{raw} must not be dialled");
            let hint = state.hint();
            assert!(hint.warning, "{raw}: a refusal is a warning");
            assert!(
                hint.text.contains("directly"),
                "{raw}: the hint must say the request still goes direct: {}",
                hint.text
            );
        }
    }

    #[test]
    fn every_supported_form_round_trips_through_its_own_scheme() {
        for (raw, scheme, curl_url) in [
            (
                "socks5://127.0.0.1:2080",
                "socks5",
                "socks5://127.0.0.1:2080",
            ),
            (
                "socks5h://127.0.0.1:2080",
                "socks5h",
                "socks5h://127.0.0.1:2080",
            ),
            ("http://proxy.local:3128", "http", "http://proxy.local:3128"),
            // Case is a detail of how the scheme was typed, not of what it means.
            (
                "SOCKS5H://127.0.0.1:2080",
                "socks5h",
                "socks5h://127.0.0.1:2080",
            ),
            // A bare address is the form a reader with a local proxy types; it means remote DNS.
            ("127.0.0.1:2080", "socks5h", "socks5h://127.0.0.1:2080"),
            // An IPv6 proxy keeps its brackets wherever it is written down.
            ("socks5://[::1]:1080", "socks5", "socks5://[::1]:1080"),
        ] {
            let proxy = ready(raw);
            assert_eq!(proxy.scheme(), scheme, "{raw}");
            assert_eq!(proxy.curl_url(), curl_url, "{raw}");
            assert_eq!(proxy.summary(), curl_url, "{raw}");
            assert_eq!(proxy.tunnel == Tunnel::HttpConnect, scheme == "http");
        }
    }

    #[test]
    fn the_hint_for_a_usable_address_is_not_a_warning() {
        let hint = ProxyState::Ready(ready("socks5h://127.0.0.1:2080")).hint();
        assert!(!hint.warning);
        assert!(
            hint.text.contains("socks5h://127.0.0.1:2080"),
            "the hint must name the address that is in use: {}",
            hint.text
        );
        assert!(
            hint.text.contains("fails the request"),
            "the hint must be honest that a dead proxy is not a silent fallback: {}",
            hint.text
        );
    }

    #[test]
    fn a_socks5h_tunnel_sends_the_destination_as_a_name() {
        const NAME: &str = "speech.platform.bing.com";
        // 3 head + 1 type + 1 length + the name + 2 port bytes.
        let proxy_server = FakeProxy::start(|socket| serve_socks5(socket, 5 + NAME.len() + 2));
        let proxy = proxy_server.proxy(Tunnel::Socks5RemoteDns);
        drop(connect_through(
            Some(&proxy),
            NAME,
            443,
            Duration::from_secs(5),
        ));
        let seen = proxy_server.bytes();
        assert_eq!(&seen[..3], &[0x05, 0x01, 0x00], "greeting: {seen:?}");
        assert_eq!(&seen[3..6], &[0x05, 0x01, 0x00], "request head: {seen:?}");
        assert_eq!(seen[6], 0x03, "the address type must be a domain name");
        assert_eq!(seen[7] as usize, NAME.len());
        assert_eq!(&seen[8..8 + NAME.len()], NAME.as_bytes());
        assert_eq!(&seen[8 + NAME.len()..], &443u16.to_be_bytes());
    }

    #[test]
    fn a_socks5_tunnel_resolves_the_destination_into_an_address() {
        let proxy_server = FakeProxy::start(|socket| serve_socks5(socket, 3 + 1 + 4 + 2));
        let proxy = proxy_server.proxy(Tunnel::Socks5LocalDns);
        drop(connect_through(
            Some(&proxy),
            "127.0.0.1",
            8443,
            Duration::from_secs(5),
        ));
        let seen = proxy_server.bytes();
        assert_eq!(seen[6], 0x01, "the address type must be IPv4");
        assert_eq!(&seen[7..11], &[127, 0, 0, 1], "the resolved address");
        assert_eq!(&seen[11..13], &8443u16.to_be_bytes());
    }

    #[test]
    fn a_socks5_refusal_is_reported_rather_than_retried_directly() {
        // `05 02 00 01 00000000 0000` — version 5, "the ruleset forbids it", an IPv4 bound address.
        const NAME: &str = "example.test";
        let proxy_server = FakeProxy::start(|socket| {
            let mut seen = serve_socks5(socket, 3 + 1 + 1 + NAME.len() + 2);
            socket
                .write_all(&[0x05, 0x02, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
                .expect("refuse the connection");
            seen.extend_from_slice(b"refused");
            seen
        });
        let proxy = proxy_server.proxy(Tunnel::Socks5RemoteDns);
        let error = connect_through(Some(&proxy), "example.test", 443, Duration::from_secs(5))
            .expect_err("a refusal must not become a direct connection");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(
            error.to_string().contains("ruleset forbids"),
            "the reason the proxy gave must reach the reader: {error}"
        );
    }

    #[test]
    fn a_greeting_the_proxy_answers_with_authentication_is_refused() {
        let proxy_server = FakeProxy::start(|socket| {
            let mut greeting = [0u8; 3];
            socket.read_exact(&mut greeting).expect("read the greeting");
            socket
                .write_all(&[0x05, 0x02])
                .expect("ask for a method we do not have");
            greeting.to_vec()
        });
        let proxy = proxy_server.proxy(Tunnel::Socks5RemoteDns);
        let error = connect_through(Some(&proxy), "example.test", 443, Duration::from_secs(5))
            .expect_err("an authenticated proxy cannot be used");
        assert!(
            error.to_string().contains("authentication"),
            "the error must name the reason: {error}"
        );
    }

    #[test]
    fn an_http_connect_tunnel_asks_for_the_authority_and_accepts_a_2xx() {
        let proxy_server = FakeProxy::start(|socket| {
            serve_http_connect(socket, "HTTP/1.1 200 Connection established\r\n\r\n")
        });
        let proxy = proxy_server.proxy(Tunnel::HttpConnect);
        let stream = connect_through(Some(&proxy), "example.test", 443, Duration::from_secs(5));
        assert!(
            stream.is_ok(),
            "a 200 must yield a stream: {:?}",
            stream.err()
        );
        drop(stream);
        let seen = proxy_server.bytes();
        let text = String::from_utf8_lossy(&seen);
        assert!(
            text.starts_with("CONNECT example.test:443 HTTP/1.1\r\n"),
            "the request line: {text:?}"
        );
        assert!(
            text.contains("Host: example.test:443\r\n"),
            "headers: {text:?}"
        );
    }

    #[test]
    fn an_http_connect_tunnel_reports_a_non_2xx() {
        let proxy_server =
            FakeProxy::start(|socket| serve_http_connect(socket, "HTTP/1.1 403 Forbidden\r\n\r\n"));
        let proxy = proxy_server.proxy(Tunnel::HttpConnect);
        let error = connect_through(Some(&proxy), "example.test", 443, Duration::from_secs(5))
            .expect_err("a refused CONNECT is an error");
        assert!(
            error.to_string().contains("403"),
            "the status must reach the reader: {error}"
        );
    }

    #[test]
    fn a_direct_connection_needs_no_proxy_at_all() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback listener");
        let address = listener.local_addr().expect("listener address");
        let accepted = thread::spawn(move || listener.accept().is_ok());
        let stream = connect_through(None, "127.0.0.1", address.port(), Duration::from_secs(5));
        assert!(stream.is_ok(), "a direct connection must still work");
        assert!(accepted.join().expect("the listener finished"));
    }

    #[test]
    fn the_connect_response_reader_stops_at_the_blank_line() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback listener");
        let address = listener.local_addr().expect("listener address");
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accept");
            socket
                .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .expect("write the response");
            // Anything after the blank line belongs to the tunnel, so the reader must leave it.
            // The client sends nothing at all here, which is the point: the reader must not need a
            // request to be answered before it can return.
            socket.write_all(b"trailing bytes").expect("write trailing");
        });
        let mut stream = TcpStream::connect(address).expect("connect to the fake proxy");
        // A read timeout, so a reader that waits for more than the blank line fails the test
        // instead of hanging the whole suite.
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("set a read timeout");
        let response = read_http_connect_response(&mut stream).expect("read the response");
        assert_eq!(response, "HTTP/1.1 200 Connection established\r\n\r\n");
        let mut trailing = String::new();
        stream
            .read_to_string(&mut trailing)
            .expect("read what followed");
        assert_eq!(
            trailing, "trailing bytes",
            "the blank line must end the read"
        );
        server.join().expect("the fake proxy finished");
    }
}
