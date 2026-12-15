//! What a car keeps its distance to, and OMSI 2's speed law for it.

/// Metres OMSI 2's driver stops short of what is ahead (`CalculatePAI`, 2.2.032 0x7da3d1:
/// the speed that stops it in the free distance less one metre).
pub const OMSI_STOP_SHORT: f32 = 1.0;
/// A driver of OMSI 2's standing behind something moves off only once this much is free
/// (the vehicle's standing flag, +0x85c, is cleared above 3 m: 2.2.032 0x7db75a).
pub const OMSI_START_ROOM: f32 = 3.0;

/// What a car keeps its distance to: the gap from its front bumper to the thing (m), how
/// fast that is moving along the car's way (m/s) and how it is speeding up (m/s²).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lead {
    pub gap: f32,
    pub speed: f32,
    pub acc: f32,
}

impl Lead {
    /// The nearer (more constraining) of two.
    pub fn min(a: Option<Lead>, b: Option<Lead>) -> Option<Lead> {
        match (a, b) {
            (Some(x), Some(y)) => Some(if y.gap < x.gap { y } else { x }),
            (x, None) => x,
            (None, y) => y,
        }
    }
}

/// Seconds a vehicle needs to cover `dist` metres from speed `v`, speeding up at `a` to at
/// most `v_max` (the earliest it can be there when nothing holds it back).
pub fn arrival_time(dist: f32, v: f32, a: f32, v_max: f32) -> f32 {
    if dist <= 0.0 {
        return 0.0;
    }
    let (v, a) = (v.max(0.0), a.max(0.05));
    let v_max = v_max.max(v).max(0.1);
    // speeding up to v_max takes (v_max - v) / a seconds and that much road
    let t_up = (v_max - v) / a;
    let d_up = (v + v_max) * 0.5 * t_up;
    if dist <= d_up {
        (-v + (v * v + 2.0 * a * dist).sqrt()) / a
    } else {
        t_up + (dist - d_up) / v_max
    }
}

/// OMSI 2's free distance to a vehicle ahead (`GetStreetConditions`, FUN_007156e0 called at
/// 2.2.032 0x719a8b): the gap stretched by how slowly it is closed, `v / (v - v_lead)` (at most ten
/// times), the stretch fading out while either of the two goes slower than 5 m/s. A leader
/// that stands, or one met coming the other way, gives the gap as it is or less.
pub fn omsi_free(gap: f32, v: f32, v_lead: f32) -> f32 {
    let closing = v - v_lead;
    let mut f = if 0.1 * v < closing { v / closing } else { 10.0 };
    for w in [v, v_lead.abs()] {
        if w <= 0.0 {
            f = 1.0;
        } else if w < 5.0 {
            f = (1.0 - w / 5.0) + w / 5.0 * f;
        }
    }
    gap * f
}

/// OMSI 2's speed law (`CalculatePAI`): never faster than stops the car `OMSI_STOP_SHORT`
/// before what is ahead at `brake` (m/s²) - its free distance to the vehicle ahead
/// (`omsi_free`) or to the line it has to stop at (`line`, from its front) - and from a
/// standstill not before `OMSI_START_ROOM` is free. `v0` is the speed before the step, `v1`
/// the one the following wants; the result is the speed after it.
pub fn omsi_speed(v0: f32, v1: f32, lead: Option<Lead>, line: Option<f32>, brake: f32) -> f32 {
    let to_lead = lead.map_or(f32::INFINITY, |l| omsi_free(l.gap, v0, l.speed));
    let free = to_lead.min(line.unwrap_or(f32::INFINITY));
    if !free.is_finite() {
        return v1;
    }
    if v0 < 0.05 && free < OMSI_START_ROOM {
        return 0.0;
    }
    v1.min((2.0 * brake.max(0.1) * (free - OMSI_STOP_SHORT).max(0.0)).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omsi_stretches_the_gap_by_how_slowly_it_is_closed() {
        // the same speed: ten times; closing at half: twice; a standing leader: as it is
        assert_eq!(omsi_free(4.0, 14.0, 14.0), 40.0);
        assert!((omsi_free(4.0, 14.0, 7.0) - 8.0).abs() < 1e-4);
        assert_eq!(omsi_free(4.0, 14.0, 0.0), 4.0);
        // coming the other way it shrinks; slow, it fades back to the gap
        assert!(omsi_free(10.0, 10.0, -10.0) < 10.0);
        assert!((omsi_free(4.0, 0.0, 10.0) - 4.0).abs() < 1e-4);
    }

    #[test]
    fn omsi_never_drives_faster_than_stops_it_a_metre_short() {
        let lead = |gap, speed| {
            Some(Lead {
                gap,
                speed,
                acc: 0.0,
            })
        };
        // a bus that stands 10 m ahead: at most sqrt(2 * 3 * 9) whatever the following wants
        let v = omsi_speed(15.0, 15.0, lead(10.0, 0.0), None, 3.0);
        assert!((v - (2.0f32 * 3.0 * 9.0).sqrt()).abs() < 1e-4, "{v}");
        // driving along behind it at its speed, close: not held
        assert_eq!(omsi_speed(14.0, 14.0, lead(6.0, 14.0), None, 3.0), 14.0);
        // the line of a red light 5 m ahead of the front
        let v = omsi_speed(10.0, 10.0, None, Some(5.0), 3.0);
        assert!((v - (2.0f32 * 3.0 * 4.0).sqrt()).abs() < 1e-4, "{v}");
        // standing, it waits for 3 m before moving off
        assert_eq!(omsi_speed(0.0, 0.5, lead(2.5, 2.0), None, 3.0), 0.0);
        assert!(omsi_speed(0.0, 0.5, lead(3.5, 2.0), None, 3.0) > 0.0);
        // nothing ahead: whatever the following wants
        assert_eq!(omsi_speed(12.0, 13.0, None, None, 3.0), 13.0);
    }
}
