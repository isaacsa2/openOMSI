use super::*;

#[test]
fn a_driver_with_a_choice_keeps_out_of_a_dead_end() {
    // a lane that forks: one way ends after 50 m, the other runs round a long loop
    let a = LaneBuilder::arc(DVec3::ZERO, 0.0, 30.0, 0.0, 0.0, LaneKind::Street, 3.0);
    let dead = LaneBuilder::arc(
        DVec3::new(0.0, 30.0, 0.0),
        10.0,
        50.0,
        0.0,
        0.0,
        LaneKind::Street,
        3.0,
    );
    let on = LaneBuilder::arc(
        DVec3::new(0.0, 30.0, 0.0),
        350.0,
        700.0,
        0.0,
        0.0,
        LaneKind::Street,
        3.0,
    );
    let mut net = Network {
        lanes: vec![a, dead, on],
        ..Default::default()
    };
    net.link(1.5);
    assert_eq!(net.lanes[0].next.len(), 2);
    assert!(net.reach[1] < DEAD_END && net.reach[0] >= DEAD_END && net.reach[2] >= DEAD_END);
    for seed in 1..40 {
        let mut car = AiState::new(0, 0.0, seed, &LAWS);
        car.plan_next(&net);
        assert_eq!(car.planned_next, Some(2), "seed {seed}");
    }
}

#[test]
fn road_end_keeps_parked_cars_off_short_or_visible_exits() {
    let side = LaneBuilder::arc(DVec3::ZERO, 0., 50., 0., 0., LaneKind::Street, 3.);
    let end = LaneBuilder::arc(side.end(), 0., 470., 0., 0., LaneKind::Street, 3.);
    let mut net = Network {
        lanes: vec![side, end],
        ..Default::default()
    };
    net.link(1.5);
    assert!(net.can_pull_out(0, 5.));
    assert!(!net.can_pull_out(0, 40.));
    assert!(!net.can_pull_out(1, 10.));
    net.mark_visible_ends(|_| true);
    assert!(!net.can_pull_out(0, 5.));
    net.mark_visible_ends(|_| false);
    net.lanes[0].density = 0.0;
    assert!(!net.can_pull_out(0, 5.));
}

#[test]
fn a_parked_car_needs_room_from_its_position_on_a_long_lane() {
    let side = LaneBuilder::arc(DVec3::ZERO, 0., 700., 0., 0., LaneKind::Street, 3.);
    let end = LaneBuilder::arc(side.end(), 0., 400., 0., 0., LaneKind::Street, 3.);
    let mut net = Network {
        lanes: vec![side, end],
        ..Default::default()
    };
    net.link(1.5);
    assert!(net.can_pull_out(0, 590.));
    assert!(!net.can_pull_out(0, 620.));
    net.lanes[1].no_cars = true;
    net.compute_reach();
    assert!(!net.can_pull_out(0, 590.));
}

#[test]
fn two_short_exits_keep_an_unseen_way_out_and_reopen_when_the_camera_moves() {
    let street =
        |a, heading, length| LaneBuilder::arc(a, heading, length, 0., 0., LaneKind::Street, 3.);
    let fork = street(DVec3::ZERO, 0., 30.);
    let side = street(fork.end(), 15., 20.);
    let end = street(side.end(), 15., 60.);
    let other = street(fork.end(), 345., 140.);
    let mut net = Network {
        lanes: vec![fork, side, end, other],
        ..Default::default()
    };
    net.link(1.5);
    let reach = net.reach.clone();
    assert!(reach.iter().all(|&r| r < DEAD_END));
    net.mark_visible_ends(|p| p.x > 0.);
    assert_eq!(net.visible_end, [false, true, true, false]);
    for seed in 1..20 {
        assert_eq!(
            AiState::new(0, 0., seed, &LAWS).choose_after(&net, 0, &[]),
            Some(3)
        );
    }
    // A car already beyond the fork may still proceed and a bus may
    // still take its scheduled turn.
    assert_eq!(
        AiState::new(1, 0., 5, &LAWS).choose_after(&net, 1, &[]),
        Some(2)
    );
    assert_eq!(net.lanes[0].next.len(), 2);
    net.mark_visible_ends(|_| true);
    assert!(net.leads_to_visible_end(0));
    net.mark_visible_ends(|p| p.x < 0.);
    assert_eq!(net.visible_end, [false, false, false, true]);
    assert_eq!(
        AiState::new(0, 0., 5, &LAWS).choose_after(&net, 0, &[]),
        Some(1)
    );
    assert_eq!(net.reach, reach);
}

/// #5722: a road that ends out of sight still gets some of the traffic, less than the map's
/// density would send there; no lorry, and nobody into one a few car lengths long.
#[test]
fn now_and_then_a_car_drives_into_a_road_that_ends() {
    let street =
        |a, heading, length| LaneBuilder::arc(a, heading, length, 0., 0., LaneKind::Street, 3.);
    let turned = |end: f64, lorry: bool, seen: bool| {
        let road = street(DVec3::ZERO, 0., 30.);
        let on = street(road.end(), 350., 900.);
        let side = street(road.end(), 15., end);
        let mut net = Network {
            lanes: vec![road, on, side],
            ..Default::default()
        };
        net.link(1.5);
        assert_eq!(net.lanes[0].next, [1, 2]);
        net.mark_visible_ends(|p| seen && p.x > 1.);
        (1..=1000u64)
            .filter(|k| {
                let seed = k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let mut car = AiState::new(0, 0., seed, &LAWS);
                car.veh_type = if lorry { 3 } else { 0 };
                car.choose_after(&net, 0, &[]) == Some(2)
            })
            .count()
    };
    let cars = turned(300., false, false);
    assert!((100..260).contains(&cars), "{cars} of 1000");
    assert_eq!(turned(300., true, false), 0, "lorries");
    assert_eq!(turned(300., false, true), 0, "its end in view");
    assert_eq!(turned(40., false, false), 0, "a stub");
}
