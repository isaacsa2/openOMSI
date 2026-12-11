//! OMSI 2 physics regressions for passenger mass, articulated motion and road grip.

use super::*;

/// #4014: with the people aboard as its load, a bus pulls away more slowly on the same drive.
#[test]
fn a_loaded_body_pulls_away_more_slowly() {
    let speed_after = |loaded: bool| {
        let mut rb = RigidBody::from_definition(&bus(), &[]);
        rb.place(DVec3::ZERO, 0.0);
        let g = road(1e9, 0.0);
        run(&mut rb, 1.0, 0.0, 0.0, &g);
        if loaded {
            // 60 riders of 75 kg along the saloon
            let loads: Vec<(f32, Vec3)> = (0..60)
                .map(|k| (75.0, Vec3::new(0.0, -4.5 + k as f32 * 0.15, 1.2)))
                .collect();
            rb.set_load(&loads);
            run(&mut rb, 1.0, 0.0, 0.0, &g);
        }
        run(&mut rb, 5.0, 3000.0, 0.0, &g);
        rb.velocity.length()
    };
    let (empty, full) = (speed_after(false), speed_after(true));
    assert!(empty > 1.0, "{empty}");
    assert!(full < empty * 0.9, "empty {empty} m/s, full {full} m/s");
}

/// A bus with a part coupled behind, rolling free through a bend, slows down on its tyres
/// like the bus alone: the pull of the bend gives the train no speed. Taken along the body's
/// length, the towed mass let the bend push the train on - 8 m/s in, 8.8 out.
#[test]
fn a_towed_part_rolling_free_through_a_bend_gains_no_speed() {
    let g = road(1e9, 0.0);
    let part = CoupledPart {
        point: Vec3::new(0.0, -5.2, 0.5),
        dir: Vec3::Y,
        mass: 7200.0,
        driven_wheels: 0,
        radius: 0.47,
        driven_load: 0.0,
        brake: 0.0,
        load: 60000.0,
        joint_load: 6000.0,
        spin: 0.0,
        slipping: false,
        inertia_inv: DEFAULT_INERTIA_INV,
        side: Vec3::ZERO,
    };
    for (steer, fps) in [(1.0f32, 60.0f32), (-0.4, 60.0), (1.0, 30.0), (0.6, 144.0)] {
        let mut def = bus();
        def.rolling_resistance = 0.0;
        let mut rb = RigidBody::from_definition(&def, &[]);
        rb.friction = 0.85;
        rb.place(DVec3::ZERO, 0.0);
        rb.coupled = vec![part];
        let brakes = vec![0.0; rb.wheels.len()];
        run(&mut rb, 2.0, 0.0, 0.0, &g);
        rb.velocity = rb.orientation.mul_vec3(Vec3::Y) * 8.0;
        let mut top = 0.0f32;
        for _ in 0..(15.0 * fps) as usize {
            rb.step(1.0 / fps, 0.0, &brakes, steer, &g);
            top = top.max(rb.velocity.length());
        }
        assert!(
            top <= 8.0 + 1e-3 && rb.velocity.length() < 7.9,
            "steer {steer} at {fps} fps: up to {top} m/s, {} at the end",
            rb.velocity.length()
        );
    }
}

/// In the OMSI 2 model each tyre grips as OMSI's friction has it for the surface under it:
/// in the rain a road whose texture gets wet (`[moisture]`) holds 0.73, one that does not
/// 0.78, a road frozen over 0.2 - and a bus braking hard on it stops the later for it. A
/// body nothing set the weather of holds its `friction`.
#[test]
fn each_tyre_grips_as_omsi_s_friction_has_it_for_its_surface() {
    use crate::vehicle::weather::{GroundWeather, SURFACE_MOISTURE, omsi_body_mu};
    let g = road(1e9, 0.0);
    let rain = GroundWeather {
        temperature: 10.0,
        raining: true,
        ground_moisture: 255.0,
        standing_water: 0.0,
        snow_on_road: false,
    };
    let frost = GroundWeather {
        temperature: -10.0,
        raining: false,
        ..rain
    };
    // the distance braking hard from 15 m/s, and the grip each tyre had
    let stop = |ground: Option<GroundWeather>, flags: u8| {
        let mut rb = RigidBody::from_definition(&bus(), &[]);
        rb.realistic = false;
        rb.place(DVec3::ZERO, 0.0);
        run(&mut rb, 1.0, 0.0, 0.0, &g);
        rb.ground = ground;
        rb.friction = ground.as_ref().map_or(0.85, omsi_body_mu);
        for w in &mut rb.wheels {
            w.surface_flags = flags;
        }
        rb.velocity = rb.orientation.mul_vec3(Vec3::Y) * 15.0;
        for w in rb.wheels.iter_mut() {
            w.spin = 15.0 / w.radius;
        }
        let y0 = rb.position.y;
        let mut mu = 0.0;
        for _ in 0..1200 {
            rb.step(1.0 / 60.0, 0.0, &vec![60_000.0; rb.wheels.len()], 0.0, &g);
            mu = rb.friction * rb.wheels[0].mu_scale;
            if rb.forward_speed() < 0.05 {
                break;
            }
        }
        ((rb.position.y - y0) as f32, mu)
    };
    let (bare, bare_mu) = stop(None, SURFACE_MOISTURE);
    let (dry, dry_mu) = stop(Some(rain), 0);
    let (wet, wet_mu) = stop(Some(rain), SURFACE_MOISTURE);
    let (ice, ice_mu) = stop(Some(frost), SURFACE_MOISTURE);
    assert!((bare_mu - 0.85).abs() < 1e-5, "{bare_mu}");
    assert!((dry_mu - 0.78).abs() < 1e-5, "{dry_mu}");
    assert!((wet_mu - 0.73).abs() < 1e-5, "{wet_mu}");
    assert!((ice_mu - 0.2).abs() < 1e-5, "{ice_mu}");
    assert!(
        bare < dry && dry < wet && wet * 2.0 < ice,
        "stopped in {bare} m (0.85), {dry} m (0.78), {wet} m (0.73), {ice} m (ice)"
    );
}
