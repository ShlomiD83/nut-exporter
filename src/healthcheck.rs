// `--healthcheck`: ask the running exporter for its home page and exit 0 (healthy) or 1.
// The image is FROM scratch (no shell or curl), so Docker's HEALTHCHECK runs the binary itself.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use crate::config::Config;

const TIMEOUT: Duration = Duration::from_secs(3);

pub fn run(config: &Config) -> i32 {
    let addr = SocketAddr::new(check_address(config.http_address), config.http_port);
    match check(addr) {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("Health check of http://{}/ failed: {}", addr, err);
            1
        },
    }
}

// A wildcard listen address (the default "::") is reached over loopback.
fn check_address(listen: IpAddr) -> IpAddr {
    match listen {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        other => other,
    }
}

fn check(addr: SocketAddr) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(&addr, TIMEOUT).map_err(|err| err.to_string())?;
    stream.set_read_timeout(Some(TIMEOUT)).map_err(|err| err.to_string())?;
    stream.set_write_timeout(Some(TIMEOUT)).map_err(|err| err.to_string())?;
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nUser-Agent: healthcheck\r\nConnection: close\r\n\r\n")
        .map_err(|err| err.to_string())?;

    // Only the status line matters
    let mut buf = [0u8; 64];
    let mut len = 0;
    while len < 12 {
        let n = stream.read(&mut buf[len..]).map_err(|err| err.to_string())?;
        if n == 0 {
            break;
        }
        len += n;
    }
    let status_line = String::from_utf8_lossy(&buf[..len]);
    if status_line.starts_with("HTTP/1.1 200") {
        Ok(())
    } else {
        Err(format!("unexpected response: {:?}", status_line.lines().next().unwrap_or("")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard_listen_address_is_checked_over_loopback() {
        assert_eq!(check_address("::".parse().unwrap()), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(check_address("0.0.0.0".parse().unwrap()), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(check_address("192.168.1.5".parse().unwrap()), "192.168.1.5".parse::<IpAddr>().unwrap());
    }
}
