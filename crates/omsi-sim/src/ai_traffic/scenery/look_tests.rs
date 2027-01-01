use super::tests::*;
use super::*;

/// What is said to keep clear without driving ahead does so driven ahead as well: on ways
/// straight and bent, the body a little beside them and turned, among boxes all about.
#[test]
fn what_keeps_clear_is_not_touched() {
    let shape = Shape {
        front: 2.1,
        rear: 2.2,
        half_width: 0.85,
        height: 1.5,
        sections: Vec::new(),
    };
    let mut said = 0;
    for k in 0..60_000u32 {
        let at = |n: u32| (u64::from(k) * u64::from(n) % 9973) as f64 / 9973.0;
        // (a bend beginning somewhere ahead, one in three ways has none)
        let (begins, bend) = (at(31) * 70.0, if k % 3 == 0 { 0.0 } else { at(17) * 0.1 });
        let way = |d: f32| {
            let d = f64::from(d);
            let a = ((d - begins).max(0.0) * bend).min(2.0);
            if bend == 0.0 || a == 0.0 {
                return DVec3::new(0.0, d, 0.0);
            }
            let r = 1.0 / bend;
            DVec3::new(r - r * a.cos(), begins + r * a.sin(), 0.0)
        };
        let beside = |d: f32| way(d) + DVec3::X * (at(43) - 0.5) * 0.5;
        let mut body = AiBody::new(&golf(), MotionKind::Road);
        body.place(&beside, None, None, 0.0);
        body.heading += (at(53) - 0.5) * 3.0;
        let boxes: Vec<Obb> = (0..3u32)
            .map(|j| {
                let at = |n: u32| f64::from((k * 7 + j * 131) * n % 9941) / 9941.0;
                Obb {
                    heading: at(59) * std::f64::consts::TAU,
                    ..wall(
                        DVec2::new(at(3) * 8.0 - 4.0, at(29) * 50.0 - 3.0),
                        DVec2::new(0.1 + at(11), 0.1 + at(13) * 3.0),
                    )
                }
            })
            .collect();
        let (speed, distance) = (at(61) as f32 * 14.0, 10.0 + at(67) as f32 * 30.0);
        if !keeps_clear(&body, &shape, &way, distance, &boxes) {
            continue;
        }
        said += 1;
        let hit = first_contact(&body, &shape, &[], &way, 0.0, speed, distance, &boxes, true);
        assert!(hit.is_none(), "{k}: {hit:?}");
    }
    assert!(said > 2000, "said of {said}");
}

/// Leaving out what is out of reach changes nothing in what a look finds: cars and buses
/// on ways that bend one way and then the other, among boxes all about.
#[test]
fn what_is_out_of_reach_changes_no_look() {
    let (mut hits, mut spared, mut off) = (0, 0, 0.0f64);
    for k in 0..40_000u32 {
        let at = |n: u32| (u64::from(k) * u64::from(n) % 9973) as f64 / 9973.0;
        let long = k % 4 == 0;
        let (front, rear, half_width) = if long {
            (7.0, 4.5, 1.25)
        } else {
            (2.1, 2.2, 0.85)
        };
        let shape = Shape {
            front,
            rear,
            half_width,
            height: 1.5,
            sections: Vec::new(),
        };
        // (two bends in turn, a car's down to 7 m, a bus's to 12)
        let tightest = if long { 12.0 } else { 7.0 };
        let radius = [17, 19].map(|n| tightest / (1.0 - 0.98 * at(n)));
        let (begins, turns) = (at(31) * 12.0, 8.0 + at(37) * 20.0);
        let other = if k % 2 == 0 { -1.0 } else { 1.0 };
        let mut points = vec![DVec2::ZERO];
        let mut h = 0.0f64;
        for j in 0..900 {
            let d = f64::from(j) * 0.1;
            h += if d < begins {
                0.0
            } else if d < begins + turns {
                0.1 / radius[0]
            } else {
                0.1 * other / radius[1]
            };
            points.push(points[j as usize] + DVec2::new(h.sin(), h.cos()) * 0.1);
        }
        let way = |d: f32| {
            let x = (f64::from(d) * 10.0).max(0.0);
            let i = (x as usize).min(points.len() - 2);
            points[i].lerp(points[i + 1], x - i as f64).extend(0.0)
        };
        let beside = |d: f32| way(d) + DVec3::X * (at(43) - 0.5) * 0.5;
        let mut def = golf();
        if long {
            (def.axles[0].long, def.axles[1].long) = (2.0, -4.0);
            (def.rot_pnt_long, def.inv_min_turn_radius) = (-4.0, 0.1);
        }
        let mut body = AiBody::new(&def, MotionKind::Road);
        body.place(&beside, None, None, 0.0);
        body.heading += (at(53) - 0.5) * 10.0;
        let boxes: Vec<Obb> = (0..8u32)
            .map(|j| {
                let at = |n: u32| f64::from((k * 7 + j * 131) * n % 9941) / 9941.0;
                let beside = DVec2::new(at(3) - 0.5, at(29) - 0.5) * 16.0;
                Obb {
                    heading: at(59) * std::f64::consts::TAU,
                    ..wall(
                        way(at(23) as f32 * 45.0).truncate() + beside,
                        DVec2::new(0.1 + at(11), 0.1 + at(13) * 3.0),
                    )
                }
            })
            .collect();
        let (speed, distance) = (at(61) as f32 * 9.0, 10.0 + at(67) as f32 * 30.0);
        let look = |reach: f32, boxes: &[Obb]| {
            first_contact(&body, &shape, &[], &way, 0.0, speed, reach, boxes, true)
                .map(|h| (h.at, h.part, h.side, h.obstacle.center))
        };
        let (near, reach) = in_reach(&body, &shape, &way, distance, &boxes);
        let all = look(distance, &boxes);
        assert_eq!(
            look(reach, &near),
            all,
            "{k}: {} boxes, {reach} m",
            near.len()
        );
        hits += all.is_some() as u32;
        spared += (near.len() < boxes.len()) as u32;
        body.predict(&way, speed, STEP, distance, &mut |x, b| {
            let p = b.position.truncate();
            let from = ((f64::from(x) - 4.0) * 10.0).max(0.0) as usize;
            let to = (from + 120).min(points.len());
            let d = points[from..to].iter().map(|q| (*q - p).length());
            off = off.max(d.fold(f64::MAX, f64::min));
            false
        });
    }
    assert!(hits > 5000 && spared > 5000, "{hits} hits, {spared} spared");
    assert!(off < OFF_WAY, "{off:.2} m off the way");
}

/// The way laid out once is the way: on a turn, beyond what was asked for before, and behind
/// the car.
#[test]
fn the_way_laid_out_is_the_way() {
    let way = |d: f32| {
        let a = f64::from(d) / 10.0;
        DVec3::new(10.0 - 10.0 * a.cos(), 10.0 * a.sin(), 0.1 * f64::from(d))
    };
    let laid = laid_out(&way);
    for k in [0u32, 7, 3000, 12, 2999, 1501] {
        let d = 0.013 * k as f32 - 3.0;
        let off = (laid(d) - way(d)).length();
        assert!(off < 1e-3, "{off} m off at {d} m");
    }
}

/// A body said to have nothing beside it touches nothing with its next step, all along a
/// drive among boxes, some of them hard by its way.
#[test]
fn nothing_beside_is_nothing_touched() {
    let shape = Shape {
        front: 2.1,
        rear: 2.2,
        half_width: 0.85,
        height: 1.5,
        sections: Vec::new(),
    };
    let (mut said, mut touched) = (0, 0);
    for k in 0..200u32 {
        let at = |n: u32| f64::from((k * n + n) % 997) / 997.0;
        let near = (1..12)
            .map(|n| {
                wall(
                    DVec2::new((at(n * 31) - 0.5) * 30.0, at(n * 17) * 200.0),
                    DVec2::new(0.1 + at(n * 7), 0.1 + 4.0 * at(n * 5)),
                )
            })
            .collect();
        let mut guard = SceneryGuard {
            near,
            shape: shape.clone(),
            ..Default::default()
        };
        let mut body = AiBody::new(&golf(), MotionKind::Road);
        let (speed, dt) = (20.0 * at(3) as f32, 0.05);
        for _ in 0..300 {
            let beside = guard.beside(&body, speed, dt);
            body.heading = 20.0 * (body.position.y * 0.05).sin();
            let on = f64::from((speed + 3.0) * dt);
            body.position += (to_world(DVec2::new(0.0, on), body.heading)).extend(0.0);
            let me = shape.main_box(body.position.truncate(), body.heading, 0.0);
            let touches = guard.near.iter().any(|o| me.contact(o).is_some());
            assert!(beside || !touches, "way {k}: {:?}", body.position);
            said += i32::from(!beside);
            touched += i32::from(touches);
        }
    }
    assert!(
        said > 20_000 && touched > 500,
        "{said} said, {touched} touched"
    );
}
