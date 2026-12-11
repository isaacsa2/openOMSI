//! OMSI 2's per-wheel suspension strut force calculation.

use super::*;

/// Omsi.exe's strut for one wheel (see `RigidBody::step_slice`): returns the tyre's force,
/// its static part and the strut's force.
#[allow(clippy::too_many_arguments)]
pub(super) fn omsi_strut(
    w: &mut RigidWheel,
    r: f32,
    hub0: DVec3,
    position: DVec3,
    cog: Vec3,
    body_cog: Vec3,
    rot: Quat,
    up: Vec3,
    velocity: Vec3,
    omega_world: Vec3,
    h: f32,
    probe: &dyn Fn(f64, f64, f64) -> GroundProbe,
) -> (f32, f32, f32) {
    // Omsi.exe's suspension (0x7e47aa..0x7e4de8): the body hangs straight on
    // the ground point under each wheel. The spring pushes by how far the
    // ground lies over the wheel's unloaded place, times `Axle_Springfactor`
    // and `achse_feder`; below it the wheel is in the air, pushes nothing and
    // the tyres stop holding (0x7e4b13). Pressed, the damper takes
    // `achse_daempfer` times the body's upward speed where the strut acts
    // (the roll rate at `achse_maxwidth` / 2, 0x7e4899), and the whole never
    // passes `achse_maxforce` (0x7e4b71) - there is no wheel of its own mass,
    // no tyre and no bump stop between the road and the body. (Those, with a
    // tyre envelope smoothing the road, had the bus float over what it drove
    // on: "like a boat on the sea".)
    let k = w.spring * w.spring_factor.max(0.0);
    let top = hub0.z + (CLIMB * r) as f64;
    // (nothing under it: Omsi.exe's ground query looks from 3 m over the model
    // origin's plane, 0x7a0985 - a wheel that sank through a face at a joint of
    // two surfaces, or into a bridge deck, found nothing within reach, the
    // spring let go and the bus fell through the world)
    // The spring's point is where Omsi.exe puts it (0x7e47aa): on the model's
    // origin plane (z = 0) under the wheel, and its height over the ground is
    // measured straight up. Measured from the hub less the `.bus` file's tyre
    // radius instead, a mod whose tyre mesh is larger than that radius stood
    // with its wheels drawn sunk a few centimetres into the road.
    let plane0 = position
        + rot
            .mul_vec3(Vec3::new(w.attach.x, w.attach.y, 0.0) - cog)
            .as_dvec3();
    let under = probe(plane0.x, plane0.y, top)
        .below
        .or_else(|| probe(plane0.x, plane0.y, plane0.z + 3.0).below);
    // (the road's own unevenness lifts the ground under the tyre; the ground itself stays
    // what it is for everything that asks where it lies)
    let t = under.map(|g| (g - plane0.z) as f32 + w.rough);
    if let Some(g) = under {
        w.ground_z = g;
        w.ground_seen = true;
    }
    let r_out = rot.mul_vec3(w.attach - body_cog + Vec3::new(w.lever, 0.0, 0.0));
    let v_up = (velocity + omega_world.cross(r_out)).dot(up);
    let mut n = 0.0f32;
    if let Some(t) = t {
        // (a coil strut is this and nothing else: `Strut::spring` is `k * t` for it)
        if w.strut.kind == omsi_vehicle::vehicle::SuspensionKind::Air && k > 1.0 {
            w.strut
                .level(k, t, w.rest_load / k, h, w.rest_load.max(1.0));
        }
        let spring = w.strut.spring(k, t);
        if spring >= 0.0 {
            n = (spring - w.strut.damping(w.damper, v_up)).min(w.max_force);
        }
    }
    let travel = t.unwrap_or(-DROOP);
    let full = if k > 1.0 { w.max_force / k } else { BUMP };
    w.compression_rate = if w.touch.is_some() {
        (travel.clamp(-DROOP, full) - w.compression) / h
    } else {
        0.0
    };
    w.compression = travel.clamp(-DROOP, full);
    w.touch = t;
    let on = t.is_some_and(|t| k * t >= 0.0);
    w.on_ground = on;
    w.load = n.max(0.0);
    (
        if on { n.max(0.0) } else { 0.0 },
        if on { n.max(0.0) } else { 0.0 },
        n,
    )
}
