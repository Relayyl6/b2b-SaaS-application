use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use url::Url;

/// Checks whether an IPv4 address belongs to a non-public / restricted network range
/// (loopback, RFC1918 private, CGNAT, link-local / cloud metadata, broadcast, multicast, unspecified).
pub fn is_restricted_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local() // covers 169.254.0.0/16 including 169.254.169.254
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_documentation()
        // CGNAT 100.64.0.0/10
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64)
        // Reserved 0.0.0.0/8, 240.0.0.0/4, benchmarking 198.18.0.0/15
        || octets[0] == 0
        || octets[0] >= 240
        || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
}

/// Checks whether an IPv6 address belongs to a non-public / restricted network range.
pub fn is_restricted_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_restricted_ipv4(v4);
    }
    let segs = ip.segments();
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        // Unique local addresses fc00::/7
        || (segs[0] & 0xfe00) == 0xfc00
        // Link-local fe80::/10
        || (segs[0] & 0xffc0) == 0xfe80
        // Site-local deprecated fec0::/10
        || (segs[0] & 0xffc0) == 0xfec0
        // Documentation 2001:db8::/32
        || (segs[0] == 0x2001 && segs[1] == 0x0db8)
}

pub fn is_restricted_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_restricted_ipv4(v4),
        IpAddr::V6(v6) => is_restricted_ipv6(v6),
    }
}

/// Validates an external URL to mitigate SSRF attacks.
///
/// Enforces:
/// - `https` scheme only
/// - No embedded credentials (`user:pass@host`)
/// - Non-empty public host (rejects `localhost`, `*.local`, `*.internal`, cloud metadata hostnames)
/// - Rejects any literal IP in private/loopback/link-local/metadata ranges
/// - Optionally resolves DNS (`resolve_dns = true`) and rejects any restricted resolved IP
pub fn validate_external_https_url(raw: &str, resolve_dns: bool) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err("URL must be non-empty and at most 2048 characters".to_string());
    }

    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URL: {}", e))?;

    if parsed.scheme() != "https" {
        return Err("Only https:// URLs are allowed".to_string());
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("Embedded credentials in URLs are not allowed".to_string());
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| "URL must contain a valid host".to_string())?;
    let host_lower = host.to_ascii_lowercase();
    let host_unbracketed = host_lower
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(&host_lower);

    if host_unbracketed == "localhost"
        || host_unbracketed.ends_with(".localhost")
        || host_unbracketed.ends_with(".local")
        || host_unbracketed.ends_with(".internal")
        || host_unbracketed == "metadata.google.internal"
        || host_unbracketed == "metadata"
    {
        return Err("Internal or local hostnames are not allowed".to_string());
    }

    if let Ok(ip) = host_unbracketed.parse::<IpAddr>() {
        if is_restricted_ip(ip) {
            return Err("Private, loopback, or metadata IP addresses are not allowed".to_string());
        }
        return Ok(parsed);
    }

    if resolve_dns {
        let port = parsed.port_or_known_default().unwrap_or(443);
        if let Ok(addrs) = (host_unbracketed, port).to_socket_addrs() {
            for addr in addrs {
                if is_restricted_ip(addr.ip()) {
                    return Err("URL resolves to a restricted/internal IP address".to_string());
                }
            }
        }
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rejects_ssrf_targets() {
        let blocked = [
            "http://example.com/hook",
            "file:///etc/passwd",
            "ftp://example.com/a",
            "https://169.254.169.254/latest/meta-data/",
            "http://169.254.169.254/latest/meta-data/",
            "https://127.0.0.1/admin",
            "https://localhost/admin",
            "https://foo.localhost/hook",
            "https://service.internal/api",
            "https://metadata.google.internal/computeMetadata/v1/",
            "https://10.0.0.1/internal",
            "https://172.16.0.5/internal",
            "https://192.168.1.1/router",
            "https://100.64.0.1/cgnat",
            "https://[::1]/loopback",
            "https://[fe80::1]/linklocal",
            "https://[fc00::1]/ula",
            "https://[::ffff:169.254.169.254]/mapped",
            "https://user:pass@example.com/hook",
        ];

        for u in blocked {
            assert!(
                validate_external_https_url(u, false).is_err(),
                "Expected SSRF URL to be rejected: {}",
                u
            );
        }
    }

    #[test]
    fn test_allows_public_https_urls() {
        assert!(validate_external_https_url("https://hooks.example.com/v1/events", false).is_ok());
        assert!(validate_external_https_url("https://93.184.216.34/asset.glb", false).is_ok());
    }
}
