//! Opt-in, localhost-only telemetry for the independent Unreal Engine 5 visual prototype.
//! The game remains authoritative for simulation; this module never reads UDP input.
//! Enabled only when OMSI_UNREAL_BRIDGE=1. It is intentionally separate from OMSI LAN.

use serde::Serialize;
use std::net::UdpSocket;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const DESTINATION: &str = "127.0.0.1:47851";
const PERIOD: Duration = Duration::from_millis(50); // 20 Hz; bounded per-frame work.

struct Bridge {
    socket: UdpSocket,
    last_sent: Mutex<Instant>,
    sequence: AtomicU64,
}

static BRIDGE: OnceLock<Option<Bridge>> = OnceLock::new();

#[derive(Serialize)]
struct CameraSnapshot {
    position_m: [f64; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    roll_deg: f32,
    fov_deg: f32,
}

#[derive(Serialize)]
struct PlayerSnapshot {
    visible: bool,
    position_m: [f64; 3],
    heading_deg: f64,
    pitch_deg: f32,
    bank_deg: f32,
}

#[derive(Serialize)]
struct Snapshot {
    version: u8,
    sequence: u64,
    camera: CameraSnapshot,
    player: PlayerSnapshot,
}

fn position_m(value: glam::DVec3) -> Option<[f64; 3]> {
    let result = [value.x, value.y, value.z];
    result.iter().all(|v| v.is_finite()).then_some(result)
}

fn bridge() -> Option<&'static Bridge> {
    BRIDGE
        .get_or_init(|| {
            if std::env::var("OMSI_UNREAL_BRIDGE").ok().as_deref() != Some("1") {
                return None;
            }
            let socket = UdpSocket::bind("127.0.0.1:0").ok()?;
            socket.connect(DESTINATION).ok()?;
            socket.set_nonblocking(true).ok()?;
            let now = Instant::now();
            log::info!("Unreal visual prototype: sending local snapshots to {DESTINATION}");
            Some(Bridge {
                socket,
                last_sent: Mutex::new(now.checked_sub(PERIOD).unwrap_or(now)),
                sequence: AtomicU64::new(0),
            })
        })
        .as_ref()
}

/// Publish a small state snapshot after the presentation stages, without affecting physics.
/// No camera or invalid numeric data means no packet.
pub(crate) fn emit(app: &crate::app::App) {
    let Some(bridge) = bridge() else { return };
    let Ok(mut last) = bridge.last_sent.try_lock() else {
        return;
    };
    if last.elapsed() < PERIOD {
        return;
    }
    *last = Instant::now();

    let Some(camera) = app.camera.as_ref() else {
        return;
    };
    let Some(camera_position) = position_m(camera.position) else {
        return;
    };
    if ![camera.yaw, camera.pitch, camera.roll, camera.fov_deg]
        .iter()
        .all(|n| n.is_finite())
    {
        return;
    }
    let mut player = PlayerSnapshot {
        visible: false,
        position_m: [0.0; 3],
        heading_deg: 0.0,
        pitch_deg: 0.0,
        bank_deg: 0.0,
    };
    if let Some(bus) = app.player.as_ref().map(|p| &p.vehicle) {
        let heading = bus.body_heading();
        if let Some(pos) = position_m(bus.position) {
            if heading.is_finite() && bus.pitch.is_finite() && bus.bank.is_finite() {
                player = PlayerSnapshot {
                    visible: true,
                    position_m: pos,
                    heading_deg: heading,
                    pitch_deg: bus.pitch,
                    bank_deg: bus.bank,
                };
            }
        }
    }
    let snapshot = Snapshot {
        version: 1,
        sequence: bridge.sequence.fetch_add(1, Ordering::Relaxed),
        camera: CameraSnapshot {
            position_m: camera_position,
            yaw_deg: camera.yaw,
            pitch_deg: camera.pitch,
            roll_deg: camera.roll,
            fov_deg: camera.fov_deg,
        },
        player,
    };
    if let Ok(bytes) = serde_json::to_vec(&snapshot) {
        // UDP is nonblocking; lost packets never stall the game.
        let _ = bridge.socket.send(&bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonfinite_world_coordinates() {
        assert!(position_m(glam::DVec3::new(f64::NAN, 0.0, 0.0)).is_none());
        assert!(position_m(glam::DVec3::new(1.0, 2.0, 3.0)).is_some());
    }

    #[test]
    fn wire_shape_is_versioned_and_explicit() {
        let packet = Snapshot {
            version: 1,
            sequence: 42,
            camera: CameraSnapshot {
                position_m: [1.0, 2.0, 3.0],
                yaw_deg: 45.0,
                pitch_deg: 10.0,
                roll_deg: 0.0,
                fov_deg: 75.0,
            },
            player: PlayerSnapshot {
                visible: true,
                position_m: [4.0, 5.0, 6.0],
                heading_deg: 90.0,
                pitch_deg: 0.0,
                bank_deg: 0.0,
            },
        };
        let value = serde_json::to_value(&packet).unwrap();
        assert_eq!(value["version"], 1);
        assert_eq!(value["sequence"], 42);
        assert_eq!(value["camera"]["position_m"][1], 2.0);
        assert_eq!(value["player"]["visible"], true);
        assert_eq!(value["player"]["heading_deg"], 90.0);
    }
}
