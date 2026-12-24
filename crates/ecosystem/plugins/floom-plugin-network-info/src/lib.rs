//! Current Wi-Fi identity and this device's address on it (`docs/plugins.md` A7).
//!
//! [`local_ip`] ("what is my address") is answerable everywhere;
//! [`wifi_info`] ("what is the network's name") is privacy-gated on phones.
//! Android `Ok`/`None` for `<unknown ssid>`, `Err` for no `WifiManager`; Apple
//! `Ok`/`None` for no interface, `Err` for NULL `CNCopyCurrentNetworkInfo`;
//! Linux/Windows refuse. No subnet, gateway, DNS or reachability.

use std::net::{IpAddr, UdpSocket};

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "ios", target_os = "macos"))]
mod apple;

/// The identity of the current Wi-Fi network.
///
/// Each field is `None` when the platform did not name it; the crate doc's
/// table says what `None` means on each platform, because the reasons
/// differ and the caller deserves to know which wall they hit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WifiInfo {
    /// The network's SSID. On Android the platform wraps known SSIDs in
    /// literal double quotes; this crate strips them, so what arrives is
    /// the name as the user would read it.
    pub ssid: Option<String>,
    /// The access point's MAC address, `aa:bb:cc:dd:ee:ff`.
    pub bssid: Option<String>,
}

/// This device's address on the default route's network.
///
/// One `std` implementation everywhere: UDP `connect` to a public DNS address
/// consults the routing table without sending a packet, then reads the socket's
/// local address. IPv4 first, IPv6 on failure; the probe targets need only be
/// routable, not reachable.
pub fn local_ip() -> Option<IpAddr> {
    for target in ["8.8.8.8:80", "[2001:4860:4860::8888]:80"] {
        let bind_to = if target.starts_with('[') {
            "[::]:0"
        } else {
            "0.0.0.0:0"
        };
        // A let-chain, in the order the steps must happen: bind, connect,
        // read. The first step that fails means this target says nothing,
        // and the next target gets its turn.
        if let Ok(socket) = UdpSocket::bind(bind_to)
            && socket.connect(target).is_ok()
            && let Ok(addr) = socket.local_addr()
        {
            return Some(addr.ip());
        }
    }
    None
}

/// The current Wi-Fi network's SSID and BSSID, where the platform is
/// willing to name them.
///
/// Read the crate doc's table before acting on `None` fields or on `Err`:
/// the interesting states ("not associated", "not permitted", "no API")
/// map differently per platform, and each arm documents its own mapping.
pub fn wifi_info() -> Result<WifiInfo, String> {
    #[cfg(target_os = "android")]
    {
        android::wifi_info()
    }
    #[cfg(any(target_os = "ios", target_os = "macos"))]
    {
        apple::wifi_info()
    }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "macos")))]
    {
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        let reason = "wifi_info: Linux names Wi-Fi networks through NetworkManager \
                      over D-Bus, and this arm does not start a system-service conversation. \
                      A NetworkManager-backed arm would be the follow-up";
        #[cfg(target_env = "ohos")]
        let reason = "wifi_info: OpenHarmony exposes Wi-Fi state through ArkTS \
                      (@kit.ConnectivityKit), which this crate has not wired yet";
        #[cfg(not(target_os = "linux"))]
        let reason = "wifi_info: Windows names Wi-Fi networks through \
                      WlanQueryInterface (wlanapi) — a client handle, interface \
                      enumeration, and an attributes walk that this v1 deliberately \
                      leaves as a named follow-up rather than shipping an arm this \
                      build cannot run";
        Err(reason.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The host this test runs on fetched crates to build it, so it has a
    /// default route, so it has a local address on that route. This is the
    /// desktop-real doctrine again: `std` is the platform here, and the
    /// answer is a measurement the machine itself made.
    #[test]
    fn a_host_with_a_route_has_a_local_address() {
        if cfg!(any(
            target_os = "macos",
            target_os = "linux",
            target_os = "windows"
        )) {
            let ip = local_ip();
            assert!(ip.is_some(), "no local address on a machine with a route");
            // A connected UDP socket's local address is a real interface
            // address: never the unspecified address a fabricated default
            // would land on.
            let ip = ip.unwrap();
            assert!(
                !(ip.is_unspecified()),
                "the local address must name an interface, not {ip}"
            );
        }
    }

    /// Whatever the Apple arm answers, it answers *precisely*: either named
    /// fields that are non-empty and quote-free, or an `Err` that names the
    /// API and therefore the way out. Which branch a given machine takes is
    /// itself the finding — see the arm's docs for what was observed where.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[test]
    fn wifi_info_names_fields_or_names_its_reason() {
        match wifi_info() {
            Ok(info) => {
                if let Some(ssid) = &info.ssid {
                    assert!(!ssid.is_empty(), "an SSID nobody measured");
                    assert!(!ssid.starts_with('"'), "unstripped quotes: {ssid:?}");
                }
                if let Some(bssid) = &info.bssid {
                    assert!(!bssid.is_empty(), "a BSSID nobody measured");
                }
            }
            Err(reason) => {
                assert!(
                    reason.contains("CNCopy"),
                    "the refusal must name the CaptiveNetwork API it could not get \
                     past -- `CNCopySupportedInterfaces` when the interface list is \
                     unreadable (a CI runner with no Wi-Fi), `CNCopyCurrentNetworkInfo` \
                     when the SSID itself is withheld: {reason}"
                );
            }
        }
    }

    /// The desktop refusals name their doors, so the next person finds them.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "macos")))]
    #[test]
    fn the_desktop_refusal_names_the_door() {
        let err = wifi_info().unwrap_err();
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        assert!(err.contains("NetworkManager"), "{err}");
        #[cfg(target_env = "ohos")]
        assert!(err.contains("ConnectivityKit"), "{err}");
        #[cfg(target_os = "windows")]
        assert!(err.contains("WlanQueryInterface"), "{err}");
    }
}
