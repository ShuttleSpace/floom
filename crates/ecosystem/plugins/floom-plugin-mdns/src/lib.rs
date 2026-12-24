//! Discover services on the local network (mDNS / DNS-SD, `docs/plugins.md` C6).
//!
//! One protocol implementation (RFC 6762/6763 via `mdns-sd`) serves every
//! target. [`browse`] sends a bounded-window query and returns one snapshot;
//! empty means nobody answered. Android may filter multicast (`MulticastLock`
//! needs `CHANGE_WIFI_MULTICAST_STATE` + Java, absent in `hasCode="false"`
//! apps), so a phone result may be filtered rather than empty. No advertising,
//! continuous stream, or unicast DNS-SD.

use std::collections::{BTreeMap, HashSet};
use std::net::IpAddr;
use std::time::{Duration, Instant};

use mdns_sd::{RecvTimeoutError, ResolvedService, ServiceDaemon, ServiceEvent};

/// One discovered service instance, as resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    /// The instance's full name, `"printer2._ipp._tcp.local."`.
    pub fullname: String,
    /// The service type browsed, `"_ipp._tcp.local."`.
    pub service_type: String,
    /// The instance label — the part before the service type, `"printer2"`.
    pub instance: String,
    /// The host the instance runs on, `"printer2.local."`.
    pub host: String,
    /// The port on that host.
    pub port: u16,
    /// Every address the host resolved to, in the order `BTreeMap`'s keys
    /// imply — the caller picks, not this crate.
    pub addresses: Vec<IpAddr>,
    /// The instance's TXT properties, decoded. The TXT format's odd cases
    /// (binary values, duplicate keys) become `String::from_utf8_lossy` and
    /// last-write-wins here, which is what a display caller wants; a
    /// byte-exact caller has the wrong crate.
    pub properties: BTreeMap<String, String>,
}

/// Browse `service_type` (wire name, e.g. `"_http._tcp.local."`) for `duration`.
///
/// A bare `"http"` is refused before sending packets; the daemon is created for
/// the call and shut down after (binding UDP 5353 with the protocol's reuse).
pub fn browse(service_type: &str, duration: Duration) -> Result<Vec<Service>, String> {
    if !service_type.starts_with('_') || !service_type.ends_with(".local.") {
        return Err(format!(
            "mdns: `{service_type}` is not a service type — the wire name is \
             `_name._tcp.local.` or `_name._udp.local.`; the leading underscore and the \
             trailing domain are what make it one"
        ));
    }
    if duration.is_zero() {
        return Err("mdns: a browse of zero duration asks nothing".into());
    }

    let daemon = ServiceDaemon::new()
        .map_err(|e| format!("mdns: could not start the discovery daemon: {e}"))?;
    let receiver = daemon
        .browse(service_type)
        .map_err(|e| format!("mdns: could not start browsing {service_type}: {e}"))?;

    let deadline = Instant::now() + duration;
    // Keyed by fullname so a re-resolution *replaces* (network answers can
    // arrive more than once, with fresher addresses) instead of duplicating.
    let mut resolved: BTreeMap<String, Service> = BTreeMap::new();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                let service = Service::from_resolved(info.as_ref());
                resolved.insert(service.fullname.clone(), service);
            }
            Ok(ServiceEvent::ServiceRemoved(_ty, fullname)) => {
                // Gone before the deadline: the snapshot is as-of the end,
                // not as-of the moment of discovery.
                resolved.remove(&fullname);
            }
            // SearchStarted / ServiceFound (resolution pending) and
            // SearchStopped, plus any variant a newer `mdns-sd` adds: none
            // of them is an answer, and a browse that silently survived an
            // upgrade is worth more than a wildcard-free match that breaks.
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Both are cleanup of a per-call daemon; by now the answer is in hand
    // and shutdown noise must not turn a successful browse into an `Err`.
    let _ = daemon.stop_browse(service_type);
    let _ = daemon.shutdown();
    Ok(resolved.into_values().collect())
}

impl Service {
    fn from_resolved(info: &ResolvedService) -> Service {
        // "printer2._ipp._tcp.local." minus "._ipp._tcp.local." is
        // "printer2" — the instance label a caller prints.
        let instance = info
            .fullname
            .strip_suffix(&info.ty_domain)
            .unwrap_or(&info.fullname)
            .trim_end_matches('.')
            .to_string();

        // A HashSet of scoped addresses has no meaningful order; sorted
        // output is the one order two calls can agree on.
        let addresses: Vec<IpAddr> = {
            let mut set: HashSet<IpAddr> = HashSet::new();
            for scoped in &info.addresses {
                set.insert(scoped.to_ip_addr());
            }
            let mut list: Vec<IpAddr> = set.into_iter().collect();
            list.sort();
            list
        };

        let properties = info
            .txt_properties
            .iter()
            .map(|property| (property.key().to_string(), property.val_str().to_string()))
            .collect();

        Service {
            fullname: info.fullname.clone(),
            service_type: info.ty_domain.clone(),
            instance,
            host: info.host.clone(),
            port: info.port,
            addresses,
            properties,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name that is not a wire service type is refused before dispatch —
    /// no daemon, no socket, no packet — and the reason shows the shape it
    /// expects.
    #[test]
    fn a_name_that_is_not_a_service_type_is_refused_before_dispatch() {
        for bad in ["http", "_http._tcp", "printer.local.", ""] {
            let err = browse(bad, Duration::from_secs(1)).unwrap_err();
            assert!(err.contains("is not a service type"), "{bad}: {err}");
        }
        // Zero duration is a browse that cannot ask anything.
        assert!(browse("_http._tcp.local.", Duration::ZERO).is_err());
    }

    /// Real loopback roundtrip: register one daemon, discover through this
    /// crate's own daemon. Unique per-run service type (announcements linger);
    /// first label kept short because `mdns-sd` on macOS silently failed to
    /// resolve types with labels past ~16 chars (observation, not a rule).
    #[test]
    fn a_registered_service_is_discovered_on_this_host() {
        use mdns_sd::ServiceInfo;

        let service_type = format!("_mdns_{}._tcp.local.", std::process::id());
        let instance = "roundtrip";
        let port: u16 = 42424;

        let advertiser = ServiceDaemon::new().expect("the test daemon starts");
        let info = ServiceInfo::new(
            &service_type,
            instance,
            "floom-mdns-test.local.",
            IpAddr::from([127, 0, 0, 1]),
            port,
            None,
        )
        .expect("the test service description is well-formed");
        advertiser
            .register(info)
            .expect("the test service registers");

        let found = browse(&service_type, Duration::from_secs(5)).expect("the browse runs");
        let _ = advertiser.shutdown();

        let ours = found
            .iter()
            .find(|service| service.instance == instance)
            .unwrap_or_else(|| panic!("the registered service was not discovered: {found:?}"));
        assert_eq!(ours.port, port);
        assert_eq!(ours.host, "floom-mdns-test.local.");
        assert!(
            ours.addresses.contains(&IpAddr::from([127, 0, 0, 1])),
            "the registered address was not resolved: {:?}",
            ours.addresses
        );
    }
}
