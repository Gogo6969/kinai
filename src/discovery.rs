//! mDNS / Bonjour-style discovery for local-network hosts.
//!
//! When the host runs and `mdns_enabled` is true we advertise as
//! `_kinai._tcp.local.`. Every client that hasn't already paired with a host
//! browses for the same service and emits `kinai://discovery` events so the
//! UI can show "Smith Family KinAI on this network".

use std::time::Duration;

use anyhow::{Context, Result};
use mdns_sd::{DaemonStatus, ServiceDaemon, ServiceInfo};
use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};

use crate::SharedState;

const SERVICE_TYPE: &str = "_kinai._tcp.local.";

/// The browse daemon spun up by `start_browser`. Held here so other code
/// can ask it to re-emit the resolved set (e.g. when the user opens the
/// Client setup page and the original mDNS announce already fired).
static BROWSE_DAEMON: Mutex<Option<ServiceDaemon>> = Mutex::new(None);

/// How often `keep_running` looks whether a daemon is still there.
const CHECK_EVERY: Duration = Duration::from_secs(60);

/// False once the daemon's thread is gone. A daemon that is merely slow to
/// answer counts as running: starting a second one beside it would
/// announce the host twice.
async fn is_running(daemon: &ServiceDaemon) -> bool {
    let Ok(answer) = daemon.status() else {
        return false;
    };
    match tokio::time::timeout(Duration::from_secs(5), answer.recv_async()).await {
        Ok(Ok(DaemonStatus::Running(_))) | Err(_) => true,
        Ok(_) => false,
    }
}

/// Start a daemon and start it again whenever it is found gone.
///
/// Its thread reads whatever any device on the network sends. On
/// 2026-12-28 one cut-off packet crashed it, and the host could not be
/// found by new devices until KinAI was restarted, with nothing on screen
/// to say so. That packet is handled now; this is for the next one.
async fn keep_running(what: &str, every: Duration, mut start: impl FnMut() -> Result<ServiceDaemon>) {
    let mut complained = false;
    loop {
        match start() {
            Ok(daemon) => {
                complained = false;
                loop {
                    tokio::time::sleep(every).await;
                    if !is_running(&daemon).await {
                        break;
                    }
                }
                tracing::warn!("mdns: {what} had stopped; starting it again");
            }
            Err(e) => {
                // Once, not every minute: a computer can be offline for days.
                if !complained {
                    tracing::warn!("mdns: {what} could not start, will keep trying: {e:#}");
                    complained = true;
                }
                tokio::time::sleep(every).await;
            }
        }
    }
}

pub fn start_advertise(state: &SharedState, app: AppHandle) {
    if !state.config.read().host.mdns_enabled {
        return;
    }
    let cfg = state.config.read().clone();
    let port = cfg.host.port;
    let family_name = cfg.host.family_name.clone();

    tauri::async_runtime::spawn(async move {
        keep_running("advertising", CHECK_EVERY, || {
            let instance = format!("KinAI - {family_name}");
            let daemon = advertise(&family_name, &instance, port)?;
            // The instance name is "KinAI - <family name>"; the port is the
            // part worth having in the log.
            tracing::info!("mdns: advertising on port {port}");
            let _ = app.emit("kinai://mdns-advertising", serde_json::json!({"instance": instance}));
            Ok(daemon)
        })
        .await;
    });
}

fn advertise(family_name: &str, instance: &str, port: u16) -> Result<ServiceDaemon> {
    let hostname = format!("{}.local.", sanitize(family_name));
    let ip = local_ip_address::local_ip().context("no local ip available")?;
    let info = ServiceInfo::new(
        SERVICE_TYPE,
        instance,
        &hostname,
        ip.to_string().as_str(),
        port,
        &[("family", family_name), ("version", env!("CARGO_PKG_VERSION"))][..],
    )?;
    let daemon = ServiceDaemon::new()?;
    daemon.register(info)?;
    Ok(daemon)
}

pub fn start_browser(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        keep_running("searching", CHECK_EVERY, || {
            let daemon = ServiceDaemon::new()?;
            let receiver = daemon.browse(SERVICE_TYPE)?;
            // For `rescan()`.
            *BROWSE_DAEMON.lock() = Some(daemon.clone());
            tauri::async_runtime::spawn(pump_events(app.clone(), receiver));
            Ok(daemon)
        })
        .await;
    });
}

/// Forward resolved services to the UI until the channel closes.
///
/// Split out of `start_browser` so `rescan` can hand over to the receiver
/// its own `browse` call returns — see the comment there for why that
/// matters.
async fn pump_events(app: AppHandle, receiver: mdns_sd::Receiver<mdns_sd::ServiceEvent>) {
    while let Ok(event) = receiver.recv_async().await {
        if let mdns_sd::ServiceEvent::ServiceResolved(info) = event {
            let family = info
                .get_property_val_str("family")
                .unwrap_or("Unknown")
                .to_string();
            // IPv4 only: that is what a host announces, and an IPv6
            // link-local address would not work in a URL without its zone.
            let host_url = info
                .get_addresses_v4()
                .into_iter()
                .next()
                .map(|ip| format!("ws://{ip}:{}/kin", info.get_port()))
                .unwrap_or_default();
            let payload = serde_json::json!({
                "family_name": family,
                "instance": info.get_fullname(),
                "host_url": host_url,
            });
            let _ = app.emit("kinai://discovery", payload);
        }
    }
}

/// Force the browse daemon to re-issue an mDNS query. The Client setup
/// page calls this so a user who launched the app, granted Local Network
/// permission, then went looking for a host doesn't have to wait for the
/// next periodic re-announce from the host.
///
/// The returned receiver MUST be pumped. `browse` is not idempotent the
/// way this code used to assume: mdns-sd registers the listener with
/// `service_queriers.insert(ty, listener)` (service_daemon.rs), a plain
/// map insert, so a second browse for the same type REPLACES the sender.
/// Dropping the new receiver therefore closed the original one too, the
/// `while let Ok(..)` in `start_browser` fell out of its loop, and
/// discovery stayed dead until the app restarted — pressing "Scan again"
/// made things permanently worse instead of better.
pub fn rescan(app: AppHandle) -> Result<()> {
    let daemon = BROWSE_DAEMON.lock().clone();
    if let Some(daemon) = daemon {
        // End the previous subscription FIRST. This is not optional
        // hygiene: `browse` alone does not retire the old listener —
        // besides the querier map entry, the daemon keeps a sender clone
        // in its retransmission chain, which re-adds itself (with doubled
        // delay, capped at 1h) forever. With that clone alive, the old
        // pump's channel never closes, so every rescan would leak one
        // pump task and one immortal multicast-query chain. `stop_browse`
        // removes the querier entry AND prunes the retransmissions
        // (exec_command_stop_browse), so the old pump drains and exits.
        let _ = daemon.stop_browse(SERVICE_TYPE);
        let receiver = daemon.browse(SERVICE_TYPE)?;
        tauri::async_runtime::spawn(pump_events(app, receiver));
    }
    Ok(())
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// A free UDP port, so the tests stay off the real mDNS port and
    /// nothing they send leaves this machine.
    fn free_port() -> u16 {
        let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        s.local_addr().unwrap().port()
    }

    /// The 2026-12-28 crash: an NSEC answer whose data ends right after
    /// the name. mdns-sd 0.11 read past the end and its thread died.
    #[tokio::test]
    async fn a_cut_off_packet_does_not_stop_discovery() {
        let port = free_port();
        let daemon = ServiceDaemon::new_with_port(port).unwrap();
        assert!(is_running(&daemon).await);
        let name = b"\x01a\x05local\x00";
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        packet.extend(name);
        packet.extend([0, 47, 0, 1, 0, 0, 0, 120, 0, name.len() as u8]);
        packet.extend(name);
        let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        s.send_to(&packet, ("127.0.0.1", port)).unwrap();
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert!(is_running(&daemon).await);
        let _ = daemon.shutdown();
    }

    #[tokio::test]
    async fn a_daemon_that_is_gone_is_started_again() {
        let started = Arc::new(AtomicUsize::new(0));
        let count = started.clone();
        let task = tokio::spawn(async move {
            keep_running("test", Duration::from_millis(100), || {
                let daemon = ServiceDaemon::new_with_port(free_port())?;
                // The first one dies at once; the second stays.
                if count.fetch_add(1, Ordering::SeqCst) == 0 {
                    let _ = daemon.shutdown();
                }
                Ok(daemon)
            })
            .await;
        });
        tokio::time::sleep(Duration::from_millis(1500)).await;
        task.abort();
        assert_eq!(started.load(Ordering::SeqCst), 2, "started again once, then left alone");
    }

    #[tokio::test]
    async fn a_failed_start_is_tried_again() {
        let tries = Arc::new(AtomicUsize::new(0));
        let count = tries.clone();
        let task = tokio::spawn(async move {
            keep_running("test", Duration::from_millis(50), || {
                count.fetch_add(1, Ordering::SeqCst);
                Err(anyhow::anyhow!("no network"))
            })
            .await;
        });
        tokio::time::sleep(Duration::from_millis(400)).await;
        task.abort();
        assert!(tries.load(Ordering::SeqCst) >= 3);
    }
}
