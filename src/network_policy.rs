use crate::runtime_limits;
use reqwest::blocking::{Client, Response as BlockingResponse};
use socket2::{Domain, Protocol, SockAddr, Socket, Type};
use std::io::Read;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

pub const DEFAULT_NETWORK_CONNECT_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_NETWORK_READ_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_NETWORK_WRITE_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_HTTP_TIMEOUT_MS: u64 = 30_000;
pub const MAX_NETWORK_BODY_BYTES: usize = runtime_limits::MAX_NETWORK_BODY_BYTES;
pub const OUTBOUND_DESTINATION_POLICY_ENV: &str = "KUJO_NET_DESTINATION_POLICY";
pub const ALLOW_PRIVATE_DESTINATIONS_ENV: &str = "KUJO_ALLOW_PRIVATE_NETWORK_DESTINATIONS";
pub const AI_ALLOWED_ENDPOINTS_ENV: &str = "KUJO_AI_ALLOWED_ENDPOINTS";
const ALLOWED_HTTP_URL_SCHEMES: [&str; 2] = ["http", "https"];

#[cfg(test)]
pub(crate) fn test_env_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutboundDestinationPolicy {
    AllowAll,
    DenyPrivate,
}

fn parse_policy_mode() -> Result<OutboundDestinationPolicy, String> {
    match std::env::var(OUTBOUND_DESTINATION_POLICY_ENV) {
        Ok(raw) => {
            let normalized = raw.trim().to_ascii_lowercase();
            match normalized.as_str() {
                "" | "allow_all" | "allow-all" | "permissive" => {
                    Ok(OutboundDestinationPolicy::AllowAll)
                }
                "deny_private" | "deny-private" | "strict" => {
                    Ok(OutboundDestinationPolicy::DenyPrivate)
                }
                _ => Err(format!(
                    "Invalid {} value '{}'; expected one of: allow_all, deny_private",
                    OUTBOUND_DESTINATION_POLICY_ENV, raw
                )),
            }
        }
        Err(_) => Ok(OutboundDestinationPolicy::AllowAll),
    }
}

fn private_destination_override_enabled() -> bool {
    match std::env::var(ALLOW_PRIVATE_DESTINATIONS_ENV) {
        Ok(raw) => matches!(raw.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"),
        Err(_) => false,
    }
}

fn is_blocked_destination(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            ipv4.is_private()
                || ipv4.is_loopback()
                || ipv4.is_link_local()
                || ipv4.is_multicast()
                || ipv4.is_unspecified()
        }
        IpAddr::V6(ipv6) => {
            if let Some(ipv4) = ipv6.to_ipv4_mapped() {
                return is_blocked_destination(IpAddr::V4(ipv4));
            }
            ipv6.is_loopback()
                || ipv6.is_unspecified()
                || ipv6.is_multicast()
                || ipv6.is_unique_local()
                || ipv6.is_unicast_link_local()
        }
    }
}

fn deny_private_destinations() -> Result<bool, String> {
    Ok(parse_policy_mode()? == OutboundDestinationPolicy::DenyPrivate
        && !private_destination_override_enabled())
}

fn check_destination_addresses(addresses: &[SocketAddr], surface: &str) -> Result<(), String> {
    let blocked = blocked_destination_ips(addresses.iter().map(SocketAddr::ip));
    if blocked.is_empty() {
        return Ok(());
    }
    Err(blocked_destination_message(surface, &blocked))
}

fn blocked_destination_message(surface: &str, blocked: &[IpAddr]) -> String {
    format!(
        "{} blocked by outbound destination policy 'deny_private' (resolved to blocked addresses: {}). Set {}=1 to allow trusted local/private destinations.",
        surface, blocked.iter().map(IpAddr::to_string).collect::<Vec<_>>().join(", "),
        ALLOW_PRIVATE_DESTINATIONS_ENV
    )
}

fn blocked_destination_ips(addresses: impl IntoIterator<Item = IpAddr>) -> Vec<IpAddr> {
    let mut blocked: Vec<_> =
        addresses.into_iter().filter(|ip| is_blocked_destination(*ip)).collect();
    blocked.sort_unstable();
    blocked.dedup();
    blocked
}

fn checked_socket_addresses(
    address: impl ToSocketAddrs,
    surface: &str,
) -> Result<Vec<SocketAddr>, String> {
    let strict = deny_private_destinations()?;
    let addresses: Vec<_> = address
        .to_socket_addrs()
        .map_err(|error| format!("{} failed to resolve network destination: {}", surface, error))?
        .collect();
    if strict {
        check_destination_addresses(&addresses, surface)?;
    }
    Ok(addresses)
}

pub(crate) fn udp_destination(host: &str, port: i64) -> Result<SocketAddr, String> {
    if !(1..=65535).contains(&port) {
        return Err("udp_send_to failed: destination port must be 1-65535".to_owned());
    }
    checked_socket_addresses((host, port as u16), "udp_send_to")?
        .into_iter()
        .next()
        .ok_or_else(|| "udp_send_to failed: no socket addresses resolved".to_owned())
}

// Validate the address set returned to reqwest's connector, rather than a
// separate DNS lookup whose answer can change before the socket opens.
pub(crate) struct StrictDnsResolver;

#[derive(Debug)]
pub(crate) struct BlockedDnsAddresses(pub(crate) Vec<IpAddr>);

impl std::fmt::Display for BlockedDnsAddresses {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&blocked_destination_message("HTTP DNS", &self.0))
    }
}

impl std::error::Error for BlockedDnsAddresses {}

impl reqwest::dns::Resolve for StrictDnsResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addresses = tokio::task::spawn_blocking(move || {
                (host.as_str(), 0).to_socket_addrs().map(|addrs| addrs.collect::<Vec<_>>())
            })
            .await??;
            let blocked = blocked_destination_ips(addresses.iter().map(SocketAddr::ip));
            if !blocked.is_empty() {
                return Err(BlockedDnsAddresses(blocked).into());
            }
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

fn strict_redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if blocked_http_literal(attempt.url()) {
            attempt.error("HTTP redirect blocked by outbound destination policy 'deny_private'")
        } else {
            // Domain names are checked by StrictDnsResolver at connection time.
            reqwest::redirect::Policy::default().redirect(attempt)
        }
    })
}

fn blocked_http_literal(url: &reqwest::Url) -> bool {
    blocked_http_literal_ip(url).is_some()
}

pub(crate) fn blocked_http_literal_ip(url: &reqwest::Url) -> Option<IpAddr> {
    let ip = match url.host()? {
        url::Host::Ipv4(ip) => IpAddr::V4(ip),
        url::Host::Ipv6(ip) => IpAddr::V6(ip),
        url::Host::Domain(_) => return None,
    };
    is_blocked_destination(ip).then_some(ip)
}

fn check_initial_http_literal(url: Option<&str>) -> Result<(), String> {
    if let Some(url) = url {
        let parsed = http_url_for_policy(url, "HTTP request")?;
        if blocked_http_literal(&parsed) {
            return Err(
                "HTTP request blocked by outbound destination policy 'deny_private'".to_owned()
            );
        }
    }
    Ok(())
}

fn blocked_addresses_for_host_port(host: &str, port: u16) -> Result<Vec<IpAddr>, String> {
    let addresses = (host, port).to_socket_addrs().map_err(|error| {
        format!("Failed to resolve network destination '{}:{}': {}", host, port, error)
    })?;

    let mut blocked = Vec::new();
    for socket_address in addresses {
        if is_blocked_destination(socket_address.ip()) {
            blocked.push(socket_address.ip());
        }
    }

    blocked.sort_unstable();
    blocked.dedup();
    Ok(blocked)
}

pub fn enforce_host_port_destination_policy(
    host: &str,
    port: i64,
    surface: &str,
) -> Result<(), String> {
    if !(1..=65535).contains(&port) {
        return Err(format!("{} failed: destination port must be 1-65535", surface));
    }

    let policy = parse_policy_mode()?;
    if policy == OutboundDestinationPolicy::AllowAll || private_destination_override_enabled() {
        return Ok(());
    }

    let port = port as u16;
    let blocked = blocked_addresses_for_host_port(host, port)?;
    if blocked.is_empty() {
        return Ok(());
    }

    let blocked_list = blocked.iter().map(IpAddr::to_string).collect::<Vec<_>>().join(", ");

    Err(format!(
        "{} blocked by outbound destination policy '{}' (resolved to blocked addresses: {}). \
Set {}=1 to allow trusted local/private destinations.",
        surface, "deny_private", blocked_list, ALLOW_PRIVATE_DESTINATIONS_ENV
    ))
}

pub fn enforce_http_url_destination_policy(url: &str, surface: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url)
        .map_err(|error| format!("{} failed: invalid URL '{}': {}", surface, url, error))?;

    let scheme = parsed.scheme().to_ascii_lowercase();
    if !ALLOWED_HTTP_URL_SCHEMES.iter().any(|allowed| *allowed == scheme) {
        return Err(format!(
            "{} failed: unsupported URL scheme '{}'; expected http or https",
            surface, scheme
        ));
    }

    let host = parsed.host().ok_or_else(|| {
        format!(
            "{} failed: URL '{}' is missing a host for destination policy evaluation",
            surface, url
        )
    })?;
    let host = match host {
        url::Host::Ipv6(ip) => ip.to_string(),
        other => other.to_string(),
    };
    let port = parsed.port_or_known_default().ok_or_else(|| {
        format!(
            "{} failed: URL '{}' has unsupported scheme/port for destination policy evaluation",
            surface, url
        )
    })? as i64;

    enforce_host_port_destination_policy(&host, port, surface)
}

fn resolved_http_destination(
    url: &str,
    surface: &str,
) -> Result<(reqwest::Url, String, Vec<SocketAddr>), String> {
    let parsed = reqwest::Url::parse(url)
        .map_err(|error| format!("{} failed: invalid URL '{}': {}", surface, url, error))?;
    let scheme = parsed.scheme().to_ascii_lowercase();
    if !ALLOWED_HTTP_URL_SCHEMES.iter().any(|allowed| *allowed == scheme) {
        return Err(format!(
            "{} failed: unsupported URL scheme '{}'; expected http or https",
            surface, scheme
        ));
    }

    let host = parsed
        .host()
        .ok_or_else(|| format!("{} failed: URL '{}' is missing a host", surface, url))?;
    let host = match host {
        url::Host::Ipv6(ip) => ip.to_string(),
        other => other.to_string(),
    };
    let port = parsed.port_or_known_default().ok_or_else(|| {
        format!(
            "{} failed: URL '{}' has unsupported scheme/port for destination resolution",
            surface, url
        )
    })?;
    let mut addresses = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|error| {
            format!(
                "{} failed to resolve network destination '{}:{}': {}",
                surface, host, port, error
            )
        })?
        .collect::<Vec<_>>();
    addresses.sort_unstable();
    addresses.dedup();
    if addresses.is_empty() {
        return Err(format!(
            "{} failed: no socket addresses resolved for '{}:{}'",
            surface, host, port
        ));
    }
    Ok((parsed, host, addresses))
}

/// Build an HTTP client whose destination resolution and redirect behavior are
/// fixed before the request is sent. `force_deny_private` cannot be relaxed by
/// the process-wide private-destination override and is intended for untrusted
/// callback destinations such as webhooks. When `pin_dns` is enabled, the same
/// validated address set is installed into reqwest so the request cannot
/// silently re-resolve to a different address after policy evaluation.
pub fn build_policy_http_client(
    url: &str,
    timeout: Duration,
    force_deny_private: bool,
    pin_dns: bool,
    follow_redirects: bool,
    surface: &str,
) -> Result<Client, String> {
    let destination = checked_destination(url, force_deny_private, follow_redirects, surface)?;
    let CheckedDestination { strict, host, addresses, .. } = destination;
    let mut builder = Client::builder().timeout(timeout);
    if !follow_redirects {
        builder = builder.redirect(reqwest::redirect::Policy::none());
    } else if strict {
        builder = builder.redirect(strict_redirect_policy());
    }
    if strict {
        builder = builder.dns_resolver(Arc::new(StrictDnsResolver));
    }
    if pin_dns || strict {
        // A proxy can resolve the hostname again and bypass the pinned answer set.
        // Explicit pinning/strict destination policy therefore requires direct transport.
        builder = builder.no_proxy().resolve_to_addrs(&host, &addresses);
    }
    builder.build().map_err(|error| format!("Failed to create HTTP client: {}", error))
}

struct CheckedDestination {
    parsed: reqwest::Url,
    host: String,
    addresses: Vec<SocketAddr>,
    strict: bool,
}

fn checked_destination(
    url: &str,
    force_deny_private: bool,
    follow_redirects: bool,
    surface: &str,
) -> Result<CheckedDestination, String> {
    let strict = force_deny_private || deny_private_destinations()?;
    let (parsed, host, addresses) = resolved_http_destination(url, surface)?;

    if force_deny_private && follow_redirects {
        return Err(format!(
            "{} failed: explicit destination policy 'deny_private' requires redirects 'none'",
            surface
        ));
    }

    if force_deny_private {
        let mut blocked = addresses
            .iter()
            .map(SocketAddr::ip)
            .filter(|address| is_blocked_destination(*address))
            .collect::<Vec<_>>();
        blocked.sort_unstable();
        blocked.dedup();
        if !blocked.is_empty() {
            return Err(format!(
                "{} blocked by explicit outbound destination policy 'deny_private' (resolved to blocked addresses: {})",
                surface,
                blocked.iter().map(IpAddr::to_string).collect::<Vec<_>>().join(", ")
            ));
        }
    } else if strict {
        check_destination_addresses(&addresses, surface)?;
    }

    Ok(CheckedDestination { parsed, host, addresses, strict })
}

// One opt-in anonymous connection per interpreter. There is no global pool,
// no wait queue, and no opportunity to carry cookies or authorization headers.
pub(crate) struct LoopbackGet {
    identity: [u8; 32],
    timeout: Duration,
    policy: OutboundDestinationPolicy,
    private_override: bool,
    client: Client,
}

impl LoopbackGet {
    pub(crate) fn acquire(
        previous: Option<Box<Self>>,
        url: &str,
        scope: &str,
        timeout: Duration,
        force_deny_private: bool,
    ) -> Result<(Client, Box<Self>), String> {
        use sha2::{Digest, Sha256};
        // The destination policy must succeed on every logical request,
        // before even looking at the idle slot. Only literals are eligible.
        let parsed = http_url_for_policy(url, "HTTP request")?;
        if parsed.scheme() != "http"
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || !matches!(parsed.host(),Some(url::Host::Ipv4(ip)) if ip.is_loopback())
                && !matches!(parsed.host(),Some(url::Host::Ipv6(ip)) if ip.is_loopback())
        {
            return Err("loopback_pool requires a literal HTTP loopback address without credentials, query or fragment".into());
        }
        let dest = checked_destination(url, force_deny_private, false, "HTTP request")?;
        let policy = parse_policy_mode()?;
        let private_override = private_destination_override_enabled();
        if dest.strict || (policy == OutboundDestinationPolicy::DenyPrivate && !private_override) {
            return Err("HTTP request blocked by private destination policy".into());
        }
        let identity: [u8; 32] = Sha256::new()
            .chain_update((scope.len() as u64).to_le_bytes())
            .chain_update(scope.as_bytes())
            .chain_update(dest.parsed.as_str().as_bytes())
            .finalize()
            .into();
        if let Some(slot) = previous {
            if slot.identity == identity
                && slot.policy == policy
                && slot.private_override == private_override
                && slot.timeout == timeout
            {
                return Ok((slot.client.clone(), slot));
            }
        }
        let client = Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .resolve_to_addrs(&dest.host, &dest.addresses)
            .pool_max_idle_per_host(1)
            .pool_idle_timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        Ok((client.clone(), Box::new(Self { identity, timeout, policy, private_override, client })))
    }
}

fn http_url_for_policy(url: &str, surface: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(url)
        .map_err(|error| format!("{} failed: invalid URL '{}': {}", surface, url, error))?;

    let scheme = parsed.scheme().to_ascii_lowercase();
    if !ALLOWED_HTTP_URL_SCHEMES.iter().any(|allowed| *allowed == scheme) {
        return Err(format!(
            "{} failed: unsupported URL scheme '{}'; expected http or https",
            surface, scheme
        ));
    }
    if parsed.host_str().is_none() {
        return Err(format!(
            "{} failed: URL '{}' is missing a host for AI endpoint allowlist evaluation",
            surface, url
        ));
    }
    if parsed.port_or_known_default().is_none() {
        return Err(format!(
            "{} failed: URL '{}' has unsupported scheme/port for AI endpoint allowlist evaluation",
            surface, url
        ));
    }

    Ok(parsed)
}

fn endpoint_path_matches_prefix(endpoint_path: &str, allowed_path: &str) -> bool {
    let prefix = allowed_path.trim_end_matches('/');
    if prefix.is_empty() {
        return true;
    }
    endpoint_path == prefix || endpoint_path.starts_with(&format!("{}/", prefix))
}

fn ai_endpoint_allowlist_entry_matches(endpoint: &reqwest::Url, allowed: &reqwest::Url) -> bool {
    if endpoint.scheme() != allowed.scheme() {
        return false;
    }

    let Some(endpoint_host) = endpoint.host_str() else {
        return false;
    };
    let Some(allowed_host) = allowed.host_str() else {
        return false;
    };
    if !endpoint_host.eq_ignore_ascii_case(allowed_host) {
        return false;
    }
    if endpoint.port_or_known_default() != allowed.port_or_known_default() {
        return false;
    }

    endpoint_path_matches_prefix(endpoint.path(), allowed.path())
}

pub fn ai_endpoint_allowed(endpoint: &str, surface: &str) -> Result<(), String> {
    let allowlist = match std::env::var(AI_ALLOWED_ENDPOINTS_ENV) {
        Ok(raw) if !raw.trim().is_empty() => raw,
        _ => return Ok(()),
    };

    ai_endpoint_allowed_by(endpoint, surface, &allowlist)
}

fn ai_endpoint_allowed_by(endpoint: &str, surface: &str, allowlist: &str) -> Result<(), String> {
    if allowlist.trim().is_empty() {
        return Ok(());
    }
    let endpoint_url = http_url_for_policy(endpoint, surface)?;
    for raw_entry in allowlist.split(',') {
        let entry = raw_entry.trim();
        if entry.is_empty() {
            continue;
        }
        let allowed_url = http_url_for_policy(entry, surface).map_err(|error| {
            format!(
                "{} failed: invalid {} entry '{}': {}",
                surface, AI_ALLOWED_ENDPOINTS_ENV, entry, error
            )
        })?;
        if ai_endpoint_allowlist_entry_matches(&endpoint_url, &allowed_url) {
            return Ok(());
        }
    }

    Err(format!(
        "{} failed: kind:\"endpoint_denied\" endpoint '{}' is not allowed by {}",
        surface, endpoint, AI_ALLOWED_ENDPOINTS_ENV
    ))
}

pub fn run_blocking_http_task<T, F>(surface: &str, task: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    match std::thread::spawn(task).join() {
        Ok(result) => result,
        Err(_) => Err(format!("{} failed: blocking HTTP worker thread panicked", surface)),
    }
}

pub fn connect_timeout() -> Duration {
    Duration::from_millis(DEFAULT_NETWORK_CONNECT_TIMEOUT_MS)
}

pub fn read_timeout() -> Duration {
    Duration::from_millis(DEFAULT_NETWORK_READ_TIMEOUT_MS)
}

pub fn write_timeout() -> Duration {
    Duration::from_millis(DEFAULT_NETWORK_WRITE_TIMEOUT_MS)
}

pub fn default_http_timeout() -> Duration {
    Duration::from_millis(DEFAULT_HTTP_TIMEOUT_MS)
}

// Retained for Rust consumers; native dispatch uses the URL-aware entrypoint.
#[allow(dead_code)]
pub fn build_http_client(timeout: Duration) -> Result<Client, String> {
    build_http_client_inner(timeout, None)
}

pub(crate) fn build_http_client_for_url(url: &str, timeout: Duration) -> Result<Client, String> {
    build_http_client_inner(timeout, Some(url))
}

/// Freeze AI egress policy for this request, including every redirect hop.
pub(crate) fn build_ai_http_client(
    url: &str,
    timeout: Duration,
    surface: &str,
) -> Result<Client, String> {
    let allowlist = std::env::var(AI_ALLOWED_ENDPOINTS_ENV).unwrap_or_default();
    ai_endpoint_allowed_by(url, surface, &allowlist)?;
    let strict = deny_private_destinations()?;
    let mut builder = Client::builder().timeout(timeout);
    if strict {
        check_initial_http_literal(Some(url))?;
        builder = builder.no_proxy().dns_resolver(Arc::new(StrictDnsResolver));
    }
    let surface = surface.to_string();
    builder = builder.redirect(reqwest::redirect::Policy::custom(move |attempt| {
        if let Err(error) = ai_endpoint_allowed_by(attempt.url().as_str(), &surface, &allowlist) {
            return attempt.error(error);
        }
        if strict && blocked_http_literal(attempt.url()) {
            return attempt
                .error("HTTP redirect blocked by outbound destination policy 'deny_private'");
        }
        reqwest::redirect::Policy::default().redirect(attempt)
    }));
    builder.build().map_err(|error| format!("Failed to create HTTP client: {}", error))
}

fn build_http_client_inner(timeout: Duration, url: Option<&str>) -> Result<Client, String> {
    let mut builder = Client::builder().timeout(timeout);
    if deny_private_destinations()? {
        check_initial_http_literal(url)?;
        builder = builder
            .no_proxy()
            .dns_resolver(Arc::new(StrictDnsResolver))
            .redirect(strict_redirect_policy());
    }
    builder.build().map_err(|error| format!("Failed to create HTTP client: {}", error))
}

// Retained for Rust consumers; native dispatch uses the URL-aware entrypoint.
#[allow(dead_code)]
pub fn build_async_http_client(timeout: Duration) -> Result<reqwest::Client, String> {
    build_async_http_client_inner(timeout, None)
}

pub(crate) fn build_async_http_client_for_url(
    url: &str,
    timeout: Duration,
) -> Result<reqwest::Client, String> {
    build_async_http_client_inner(timeout, Some(url))
}

fn build_async_http_client_inner(
    timeout: Duration,
    url: Option<&str>,
) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder().timeout(timeout);
    if deny_private_destinations()? {
        check_initial_http_literal(url)?;
        builder = builder
            .no_proxy()
            .dns_resolver(Arc::new(StrictDnsResolver))
            .redirect(strict_redirect_policy());
    }
    builder.build().map_err(|error| format!("Failed to create async HTTP client: {}", error))
}

pub fn read_http_response_bytes(
    response: BlockingResponse,
    surface: &str,
) -> Result<(u16, reqwest::header::HeaderMap, Vec<u8>), String> {
    read_http_response_bytes_bounded(response, surface, MAX_NETWORK_BODY_BYTES)
}

pub fn read_http_response_bytes_bounded(
    response: BlockingResponse,
    surface: &str,
    max_body_bytes: usize,
) -> Result<(u16, reqwest::header::HeaderMap, Vec<u8>), String> {
    if max_body_bytes == 0 || max_body_bytes > MAX_NETWORK_BODY_BYTES {
        return Err(format!(
            "{} failed: response body limit must be 1-{} bytes",
            surface, MAX_NETWORK_BODY_BYTES
        ));
    }
    let status = response.status().as_u16();
    let headers = response.headers().clone();

    if let Some(content_length) = response.content_length() {
        if content_length > max_body_bytes as u64 {
            return Err(format!(
                "{} failed: response body exceeds maximum network body size ({} bytes > {} bytes)",
                surface, content_length, max_body_bytes
            ));
        }
    }

    let max_plus_one = (max_body_bytes as u64).saturating_add(1);
    let mut bytes = Vec::new();
    response
        .take(max_plus_one)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{} failed while reading response body: {}", surface, error))?;

    if bytes.len() > max_body_bytes {
        return Err(format!(
            "{} failed: response body exceeds maximum network body size ({} bytes > {} bytes)",
            surface,
            bytes.len(),
            max_body_bytes
        ));
    }

    Ok((status, headers, bytes))
}

pub async fn read_async_http_response_text(
    mut response: reqwest::Response,
    surface: &str,
) -> Result<(u16, reqwest::header::HeaderMap, String), String> {
    let status = response.status().as_u16();
    let headers = response.headers().clone();

    if let Some(content_length) = response.content_length() {
        if content_length > MAX_NETWORK_BODY_BYTES as u64 {
            return Err(format!(
                "{} failed: response body exceeds maximum network body size ({} bytes > {} bytes)",
                surface, content_length, MAX_NETWORK_BODY_BYTES
            ));
        }
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("{} failed while reading response body: {}", surface, error))?
    {
        let next_len = bytes.len().saturating_add(chunk.len());
        if next_len > MAX_NETWORK_BODY_BYTES {
            return Err(format!(
                "{} failed: response body exceeds maximum network body size ({} bytes > {} bytes)",
                surface, next_len, MAX_NETWORK_BODY_BYTES
            ));
        }
        bytes.extend_from_slice(&chunk);
    }

    let body = String::from_utf8(bytes).map_err(|error| {
        format!("{} failed: response body is not valid UTF-8: {}", surface, error)
    })?;

    Ok((status, headers, body))
}

pub fn apply_tcp_stream_timeouts(stream: &TcpStream, surface: &str) -> Result<(), String> {
    stream
        .set_read_timeout(Some(read_timeout()))
        .map_err(|error| format!("{} failed to set read timeout: {}", surface, error))?;
    stream
        .set_write_timeout(Some(write_timeout()))
        .map_err(|error| format!("{} failed to set write timeout: {}", surface, error))?;
    Ok(())
}

pub fn apply_udp_socket_timeouts(socket: &UdpSocket, surface: &str) -> Result<(), String> {
    socket
        .set_read_timeout(Some(read_timeout()))
        .map_err(|error| format!("{} failed to set read timeout: {}", surface, error))?;
    socket
        .set_write_timeout(Some(write_timeout()))
        .map_err(|error| format!("{} failed to set write timeout: {}", surface, error))?;
    Ok(())
}

pub fn connect_tcp_stream(address: &str, surface: &str) -> Result<TcpStream, String> {
    let timeout = connect_timeout();
    let addresses = checked_socket_addresses(address, surface)?;

    let mut last_error = None;
    for candidate in addresses {
        match TcpStream::connect_timeout(&candidate, timeout) {
            Ok(stream) => {
                apply_tcp_stream_timeouts(&stream, surface)?;
                return Ok(stream);
            }
            Err(error) => {
                last_error = Some(error);
            }
        }
    }

    match last_error {
        Some(error) => Err(format!("{} failed to connect to '{}': {}", surface, address, error)),
        None => Err(format!("{} failed: no socket addresses resolved for '{}'", surface, address)),
    }
}

pub fn connect_tcp_stream_bound(
    host: &str,
    port: u16,
    source_ip: &str,
    surface: &str,
) -> Result<TcpStream, String> {
    let source = source_ip.parse::<IpAddr>().map_err(|error| {
        format!("{} failed: source_ip must be an IP literal: {}", surface, error)
    })?;
    if source.is_unspecified() || source.is_multicast() {
        return Err(format!("{} failed: source_ip must be a unicast local address", surface));
    }

    let mut candidates = checked_socket_addresses((host, port), surface)?
        .into_iter()
        .filter(|candidate| candidate.is_ipv4() == source.is_ipv4())
        .collect::<Vec<_>>();
    candidates.sort_unstable();
    candidates.dedup();
    if candidates.is_empty() {
        return Err(format!(
            "{} failed: no destination addresses match source_ip address family",
            surface
        ));
    }

    let source_address = SocketAddr::new(source, 0);
    let mut last_error = None;
    for candidate in candidates {
        let domain = Domain::for_address(candidate);
        let socket = match Socket::new(domain, Type::STREAM, Some(Protocol::TCP)) {
            Ok(socket) => socket,
            Err(error) => {
                last_error = Some(error);
                continue;
            }
        };
        if let Err(error) = socket.bind(&SockAddr::from(source_address)) {
            last_error = Some(error);
            continue;
        }
        match socket.connect_timeout(&SockAddr::from(candidate), connect_timeout()) {
            Ok(()) => {
                let stream: TcpStream = socket.into();
                apply_tcp_stream_timeouts(&stream, surface)?;
                return Ok(stream);
            }
            Err(error) => last_error = Some(error),
        }
    }

    match last_error {
        Some(error) => Err(format!(
            "{} failed to connect to '{}:{}' from '{}': {}",
            surface, host, port, source_ip, error
        )),
        None => Err(format!(
            "{} failed: no destination addresses resolved for '{}:{}'",
            surface, host, port
        )),
    }
}

pub fn validate_receive_size(size: i64, surface: &str) -> Result<usize, String> {
    if size <= 0 {
        return Err(format!("{} size must be positive", surface));
    }

    let size = size as usize;
    if size > MAX_NETWORK_BODY_BYTES {
        return Err(format!(
            "{} size exceeds maximum network body size ({} bytes > {} bytes)",
            surface, size, MAX_NETWORK_BODY_BYTES
        ));
    }

    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_slot_rechecks_authority_and_rejects_ambient_identity() {
        with_policy_env(None, None, || {
            let origin = "http://127.0.0.1:8080/";
            let acquire = |prior, url, strict| {
                LoopbackGet::acquire(prior, url, "fixture", Duration::from_secs(1), strict)
            };
            let (_, slot) = acquire(None, origin, false).expect("loopback slot");
            assert!(acquire(Some(slot), origin, true).is_err());
            for url in [
                "http://localhost/",
                "https://127.0.0.1/",
                "http://user@127.0.0.1/",
                "http://127.0.0.1/?test",
                "http://127.0.0.1/#fragment",
                "http://192.0.2.1/",
            ] {
                assert!(acquire(None, url, false).is_err());
            }
        });
    }

    fn with_policy_env<F, T>(policy: Option<&str>, allow_private: Option<&str>, run: F) -> T
    where
        F: FnOnce() -> T,
    {
        let _guard = test_env_lock().lock().expect("env lock should not be poisoned");
        let previous_policy = std::env::var(OUTBOUND_DESTINATION_POLICY_ENV).ok();
        let previous_allow = std::env::var(ALLOW_PRIVATE_DESTINATIONS_ENV).ok();

        match policy {
            Some(value) => std::env::set_var(OUTBOUND_DESTINATION_POLICY_ENV, value),
            None => std::env::remove_var(OUTBOUND_DESTINATION_POLICY_ENV),
        }
        match allow_private {
            Some(value) => std::env::set_var(ALLOW_PRIVATE_DESTINATIONS_ENV, value),
            None => std::env::remove_var(ALLOW_PRIVATE_DESTINATIONS_ENV),
        }

        let result = run();

        match previous_policy {
            Some(value) => std::env::set_var(OUTBOUND_DESTINATION_POLICY_ENV, value),
            None => std::env::remove_var(OUTBOUND_DESTINATION_POLICY_ENV),
        }
        match previous_allow {
            Some(value) => std::env::set_var(ALLOW_PRIVATE_DESTINATIONS_ENV, value),
            None => std::env::remove_var(ALLOW_PRIVATE_DESTINATIONS_ENV),
        }

        result
    }

    fn with_ai_allowlist_env<F, T>(allowlist: Option<&str>, run: F) -> T
    where
        F: FnOnce() -> T,
    {
        let _guard = test_env_lock().lock().expect("env lock should not be poisoned");
        let previous = std::env::var(AI_ALLOWED_ENDPOINTS_ENV).ok();

        match allowlist {
            Some(value) => std::env::set_var(AI_ALLOWED_ENDPOINTS_ENV, value),
            None => std::env::remove_var(AI_ALLOWED_ENDPOINTS_ENV),
        }

        let result = run();

        match previous {
            Some(value) => std::env::set_var(AI_ALLOWED_ENDPOINTS_ENV, value),
            None => std::env::remove_var(AI_ALLOWED_ENDPOINTS_ENV),
        }

        result
    }

    #[test]
    fn outbound_policy_default_mode_allows_loopback_destinations() {
        with_policy_env(None, None, || {
            enforce_host_port_destination_policy("127.0.0.1", 8080, "tcp_connect")
                .expect("default policy should keep backward-compatible permissive behavior");
        });
    }

    #[test]
    fn mapped_ipv4_preserves_underlying_destination_policy() {
        for address in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "224.0.0.1",
            "0.0.0.0",
            "93.184.216.34",
        ] {
            let ip: std::net::Ipv4Addr = address.parse().unwrap();
            assert_eq!(
                is_blocked_destination(IpAddr::V6(ip.to_ipv6_mapped())),
                is_blocked_destination(IpAddr::V4(ip)),
                "{address}"
            );
        }
    }

    #[test]
    fn strict_policy_checks_actual_socket_and_http_dns_addresses() {
        with_policy_env(Some("deny_private"), None, || {
            assert!(connect_tcp_stream("127.0.0.1:1", "tcp_connect")
                .unwrap_err()
                .contains("blocked by outbound"));
            assert!(connect_tcp_stream_bound("::ffff:127.0.0.1", 1, "::1", "tcp_connect_bound")
                .unwrap_err()
                .contains("blocked by outbound"));
            assert!(udp_destination("::ffff:127.0.0.1", 1)
                .unwrap_err()
                .contains("blocked by outbound"));
            for url in ["http://127.0.0.1:1/", "http://[::1]:1/", "http://[::ffff:127.0.0.1]:1/"] {
                assert!(build_http_client_for_url(url, default_http_timeout())
                    .unwrap_err()
                    .contains("blocked by outbound"));
                assert!(build_async_http_client_for_url(url, default_http_timeout())
                    .unwrap_err()
                    .contains("blocked by outbound"));
                assert!(enforce_http_url_destination_policy(url, "test")
                    .unwrap_err()
                    .contains("blocked by outbound"));
            }
            use reqwest::dns::Resolve;
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let result = runtime.block_on(StrictDnsResolver.resolve("localhost".parse().unwrap()));
            assert!(result.err().unwrap().to_string().contains("blocked by outbound"));
            let mixed = ["93.184.216.34:80".parse().unwrap(), "127.0.0.1:80".parse().unwrap()];
            assert!(check_destination_addresses(&mixed, "mixed DNS").is_err());
        });
    }

    #[test]
    fn strict_http_transports_reject_private_redirect_hops() {
        with_policy_env(Some("deny_private"), None, || {
            for asynchronous in [false, true] {
                for destination in
                    ["http://127.0.0.1:1/private", "http://[::ffff:127.0.0.1]:1/private"]
                {
                    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
                    let start = format!("http://{}/start", server.server_addr());
                    let worker = std::thread::spawn(move || {
                        let request = server
                            .recv_timeout(Duration::from_secs(5))
                            .unwrap()
                            .expect("initial request");
                        request
                            .respond(tiny_http::Response::empty(302).with_header(
                                tiny_http::Header::from_bytes("Location", destination).unwrap(),
                            ))
                            .unwrap();
                    });
                    // This low-level builder deliberately bypasses initial URL
                    // preflight to simulate a public server using local sockets.
                    let error = if asynchronous {
                        tokio::runtime::Runtime::new().unwrap().block_on(async {
                            build_async_http_client(default_http_timeout())
                                .unwrap()
                                .get(&start)
                                .send()
                                .await
                                .unwrap_err()
                        })
                    } else {
                        build_http_client(default_http_timeout())
                            .unwrap()
                            .get(&start)
                            .send()
                            .unwrap_err()
                    };
                    worker.join().unwrap();
                    assert!(error.is_redirect(), "{error:?}");
                    assert!(format!("{error:?}").contains("deny_private"));
                }
            }
        });
    }

    #[test]
    fn strict_redirect_policy_preserves_public_hops_and_default_loop_bound() {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let address = server.server_addr().to_ip().unwrap();
        let worker = std::thread::spawn(move || {
            for _ in 0..14 {
                let Some(request) = server.recv_timeout(Duration::from_secs(5)).unwrap() else {
                    break;
                };
                let response = if request.url() == "/done" {
                    tiny_http::Response::empty(200)
                } else {
                    let path = if request.url() == "/start" { "done" } else { "loop" };
                    tiny_http::Response::empty(302).with_header(
                        tiny_http::Header::from_bytes(
                            "Location",
                            format!("http://public.test:{}/{path}", address.port()),
                        )
                        .unwrap(),
                    )
                };
                request.respond(response).unwrap();
            }
        });
        // DNS override is test-only; production validates all pinned addresses.
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .resolve("public.test", address)
            .redirect(strict_redirect_policy())
            .build()
            .unwrap();
        assert_eq!(
            client
                .get(format!("http://public.test:{}/start", address.port()))
                .send()
                .unwrap()
                .status(),
            200
        );
        let error =
            client.get(format!("http://public.test:{}/loop", address.port())).send().unwrap_err();
        assert!(error.is_redirect());
        worker.join().unwrap();
    }

    #[test]
    fn outbound_policy_deny_private_blocks_loopback_destinations() {
        with_policy_env(Some("deny_private"), None, || {
            let error = enforce_host_port_destination_policy("127.0.0.1", 8080, "tcp_connect")
                .expect_err("deny_private should reject loopback destinations");
            assert!(error.contains("blocked by outbound destination policy"));
            assert!(error.contains("127.0.0.1"));
            assert!(error.contains(ALLOW_PRIVATE_DESTINATIONS_ENV));
        });
    }

    #[test]
    fn outbound_policy_deny_private_allows_public_ip_destinations() {
        with_policy_env(Some("deny_private"), None, || {
            enforce_host_port_destination_policy("93.184.216.34", 80, "tcp_connect")
                .expect("public destinations should not be blocked");
        });
    }

    #[test]
    fn outbound_policy_override_allows_private_destinations_in_strict_mode() {
        with_policy_env(Some("deny_private"), Some("1"), || {
            enforce_host_port_destination_policy("127.0.0.1", 8080, "tcp_connect")
                .expect("override should permit trusted local destinations");
        });
    }

    #[test]
    fn outbound_policy_invalid_mode_returns_deterministic_error() {
        with_policy_env(Some("invalid_mode"), None, || {
            let error = enforce_host_port_destination_policy("93.184.216.34", 80, "tcp_connect")
                .expect_err("invalid policy mode should fail deterministically");
            assert!(error.contains("Invalid"));
            assert!(error.contains(OUTBOUND_DESTINATION_POLICY_ENV));
        });
    }

    #[test]
    fn outbound_policy_http_url_evaluation_blocks_loopback_when_strict() {
        with_policy_env(Some("deny_private"), None, || {
            let error = enforce_http_url_destination_policy("http://127.0.0.1:8080", "HTTP GET")
                .expect_err("strict policy should reject loopback URLs");
            assert!(error.contains("blocked by outbound destination policy"));
            assert!(error.contains("127.0.0.1"));
        });
    }

    #[test]
    fn outbound_policy_http_url_evaluation_rejects_unsupported_scheme() {
        with_policy_env(None, None, || {
            let error = enforce_http_url_destination_policy("ftp://127.0.0.1", "HTTP GET")
                .expect_err("unsupported URL schemes should be rejected deterministically");
            assert!(error.contains("unsupported URL scheme 'ftp'"));
            assert!(error.contains("expected http or https"));
        });
    }

    #[test]
    fn explicit_http_policy_cannot_be_relaxed_by_private_destination_override() {
        with_policy_env(None, Some("1"), || {
            let error = build_policy_http_client(
                "http://127.0.0.1:8080",
                default_http_timeout(),
                true,
                true,
                false,
                "webhook",
            )
            .expect_err("explicit deny_private must reject loopback even with the global override");
            assert!(error.contains("explicit outbound destination policy 'deny_private'"));
            assert!(error.contains("127.0.0.1"));
        });
    }

    #[test]
    fn policy_http_client_rejects_unsupported_scheme_before_resolution() {
        let error = build_policy_http_client(
            "ftp://127.0.0.1/file",
            default_http_timeout(),
            true,
            true,
            false,
            "webhook",
        )
        .expect_err("unsupported schemes must fail closed");
        assert!(error.contains("unsupported URL scheme 'ftp'"));
    }

    #[test]
    fn explicit_http_policy_requires_redirects_none() {
        let error = build_policy_http_client(
            "http://93.184.216.34/callback",
            default_http_timeout(),
            true,
            true,
            true,
            "webhook",
        )
        .expect_err("strict destination policy must not allow unchecked redirect hops");
        assert!(error.contains("requires redirects 'none'"));
    }

    #[test]
    fn ai_endpoint_allowlist_unset_allows_endpoint() {
        with_ai_allowlist_env(None, || {
            ai_endpoint_allowed("https://api.example.test/v1/chat/completions", "ai_chat")
                .expect("unset AI allowlist should preserve trusted default behavior");
        });
    }

    #[test]
    fn ai_endpoint_allowlist_matches_scheme_host_port_and_path_prefix() {
        with_ai_allowlist_env(
            Some("https://api.example.test/v1, http://localhost:11434/api"),
            || {
                ai_endpoint_allowed("https://api.example.test/v1/chat/completions", "ai_chat")
                    .expect("matching scheme, host, port, and path prefix should be allowed");
                ai_endpoint_allowed("http://localhost:11434/api/chat", "ai_chat")
                    .expect("explicit port and path prefix should be allowed");
            },
        );
    }

    #[test]
    fn ai_endpoint_allowlist_rejects_non_matching_host() {
        with_ai_allowlist_env(Some("https://api.example.test/v1"), || {
            let error =
                ai_endpoint_allowed("https://other.example.test/v1/chat/completions", "ai_chat")
                    .expect_err("non-listed endpoint should be denied");
            assert!(error.contains("kind:\"endpoint_denied\""));
            assert!(error.contains(AI_ALLOWED_ENDPOINTS_ENV));
        });
    }

    #[test]
    fn ai_endpoint_allowlist_rejects_non_matching_path_prefix() {
        with_ai_allowlist_env(Some("https://api.example.test/v1"), || {
            let error =
                ai_endpoint_allowed("https://api.example.test/v2/chat/completions", "ai_chat")
                    .expect_err("non-listed path prefix should be denied");
            assert!(error.contains("kind:\"endpoint_denied\""));
        });
    }

    #[test]
    fn ai_endpoint_allowlist_rejects_invalid_allowlist_entries() {
        with_ai_allowlist_env(Some("not a url"), || {
            let error =
                ai_endpoint_allowed("https://api.example.test/v1/chat/completions", "ai_chat")
                    .expect_err("invalid allowlist entries should be deterministic errors");
            assert!(error.contains("invalid KUJO_AI_ALLOWED_ENDPOINTS entry"));
            assert!(error.contains("not a url"));
        });
    }
}
