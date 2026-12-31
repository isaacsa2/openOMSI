//! A player's bus that has stood long at its line with the indicator on is let go (#5721).
//! The AI drivers have that courtesy among themselves (`courtesy`); the player's bus stood at
//! the mouth of a side road until the traffic happened to leave it a gap, which on a busy main
//! road it never did.

use super::*;

/// The most patient driver lets it go after this long (s), the least patient this much later.
const LETS_GO_AFTER: f32 = 8.0;
const LETS_GO_SPREAD: f32 = 14.0;
/// How much longer it takes a driver in a hurry (`HURRY`, as `AiState::desire`).
const HURRY_AFTER: f32 = 10.0;
const HURRY: f32 = 1.15;
/// Somebody who stands for it does so for this long (s); a bus that has not moved off by then
/// is not asked for again for `ASKS_AGAIN` s.
const STANDS_FOR: f32 = 12.0;
const ASKS_AGAIN: f32 = 30.0;
/// Once moving it is let go on for this far (m) and this long (s).
const GOES_FOR: f32 = 45.0;
const GOES_WITHIN: f32 = 20.0;
/// Its front is within this of the junction (m), to count as standing at its line.
const AT_LINE: f32 = 6.0;
/// The dark half of an indicator lamp's cycle is shorter than this (s).
const LAMP_DARK: f32 = 1.0;

/// A player's vehicle at its line, as the drivers who might let it go see it.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerWait {
    side: u8,
    dark: f32,
    /// How long it has stood there asking (s); negative: not yet to be asked for again.
    stood: f32,
    /// How long somebody has stood for it (s).
    held: f32,
    /// How far and how long it has been moving since it was let go.
    going: Option<(f32, f32)>,
}

impl PlayerWait {
    /// The indicator switched on, whether its lamp is lit now or not.
    pub fn signal(&mut self, lamp: u8, dt: f32) -> u8 {
        self.dark = if lamp == 0 { self.dark + dt } else { 0.0 };
        if lamp != 0 {
            self.side = lamp;
        } else if self.dark > LAMP_DARK {
            self.side = 0;
        }
        self.side
    }

    /// One step of `dt` s at `speed`; `held`: a car stands for it. How long it has asked to be
    /// let go (s), 0 when it does not.
    pub fn step(&mut self, dt: f32, speed: f32, at_line: bool, held: bool) -> f32 {
        if let Some((far, long)) = &mut self.going {
            *far += speed * dt;
            *long += dt;
            if *far > GOES_FOR || *long > GOES_WITHIN {
                (self.going, self.stood) = (None, 0.0);
            }
        } else if speed >= 0.3 {
            if self.held > 0.0 {
                self.going = Some((0.0, 0.0));
            } else {
                self.stood = 0.0;
            }
            self.held = 0.0;
        } else if self.stood < 0.0 {
            self.stood = (self.stood + dt).min(0.0);
        } else if at_line && matches!(self.side, 1 | 2) {
            self.stood += dt;
            if held {
                self.held += dt;
            }
            if self.held > STANDS_FOR {
                (self.stood, self.held) = (-ASKS_AGAIN, 0.0);
            }
        } else {
            (self.stood, self.held) = (0.0, 0.0);
        }
        self.stood.max(0.0)
    }
}

/// How long a player's bus must have asked before driver `car` lets it go (s).
fn lets_go_after(car: &AiCar) -> f32 {
    let nature = (car.id.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as f32 / 65536.0;
    let hurry = if car.state.desire > HURRY {
        HURRY_AFTER
    } else {
        0.0
    };
    LETS_GO_AFTER + LETS_GO_SPREAD * nature + hurry
}

impl TrafficSim {
    /// `users` with how long each has asked to be let go (`WayUser::asks`).
    pub(in crate::ai_traffic) fn note_waiting_players(&mut self, users: &mut [WayUser], dt: f32) {
        self.player_waits
            .retain(|k, _| users.iter().any(|u| u.who == *k));
        for u in users {
            let at_line = u.speed < 0.3 && self.stands_at_line(u);
            let held = u.speed < 0.3
                && self
                    .cars
                    .iter()
                    .any(|c| c.state.speed < 1.0 && c.lets_player(u.who, self.time));
            let w = self.player_waits.entry(u.who).or_default();
            u.asks = w.step(dt, u.speed, at_line, held);
        }
    }

    /// Does `u` stand at a junction without lights (at its line, or pulled in to turn) before
    /// a way it gives way to? Not at a roundabout: nobody stops in the ring for an entry.
    fn stands_at_line(&self, u: &WayUser) -> bool {
        let lit = |l: usize| self.net.lanes[l].traffic_light.is_some();
        if u.lanes.first().is_none_or(|&(l, _)| lit(l)) {
            return false;
        }
        u.lanes.iter().any(|&(l, d)| {
            d - u.half_len < AT_LINE
                && !lit(l)
                && self.net.crossings[l].iter().any(|c| {
                    d + c.at - c.before - u.half_len > 0.3
                        && !self.net.lanes[c.other].ring
                        && !self.net.must_yield(c.other, l)
                })
        })
    }

    /// Does car `i` let the player's vehicle `u` go before it, which comes to the meeting place
    /// `theirs` m ahead of its front, on lane `m`? The car is on its way to lane `l` of the
    /// junction, `entry` m ahead of its front, and has the right of way (or neither has).
    pub(super) fn lets_player_go(
        &self,
        i: usize,
        u: &WayUser,
        (l, m): (usize, usize),
        entry: f32,
        theirs: f32,
    ) -> bool {
        let (car, lanes) = (&self.cars[i], &self.net.lanes);
        let st = &car.state;
        let already = car.lets_player(u.who, self.time);
        u.asks > 0.0
            && (already || u.asks > lets_go_after(car))
            && theirs > 0.3
            && !self.net.must_yield(l, m)
            && !lanes[l].ring
            && lanes[l].traffic_light.is_none()
            && !car.light_hold
            && !car.is_rail()
            && !self.emergency.is_siren(car.id)
            // (a stop as comfortable as the driver likes; kept to once it has begun)
            && entry - 0.6
                > st.speed * st.speed / (2.0 * st.decel.max(0.5) * if already { 1.5 } else { 1.0 })
    }
}

impl AiCar {
    /// Is it letting the player's vehicle `who` go?
    pub(super) fn lets_player(&self, who: u32, now: f32) -> bool {
        self.letting_player
            .is_some_and(|(w, at)| w == who && now - at < 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::emergency_tests::car;
    use super::super::super::scenario_tests::{Fixture, side_road};
    use super::*;

    const DT: f32 = 0.05;

    /// The player's bus at the side road's line (its front 1.5 m short of the junction),
    /// indicating right or not, and a car every 45 m on the main road. When the first of them
    /// stands for it (s), and the hardest braking of all (m/s²).
    fn at_the_mouth(blinker: u8, secs: f32, light: bool) -> (Option<f32>, f32, TrafficSim) {
        let f = Fixture::new();
        let mut net = side_road();
        net.build_grid();
        if light {
            net.lanes[3].traffic_light = Some((0, 0));
        }
        let mut t = super::super::super::scenario_tests::traffic(&f, net);
        let (mut next, mut first, mut brake) = (0x100, None, 0.0f32);
        for (lane, s) in [(0, 20.0), (0, 65.0), (0, 110.0), (0, 155.0), (2, 40.0)] {
            next += 1;
            car(&mut t, &f, lane, s, next, 12.0);
        }
        let bus = (DVec3::new(0.0, -17.5, 0.0), 0.0, 6.0, 1.25, 0.0);
        for k in 0..(secs / DT) as usize {
            // (the lamp: half a second on, half a second off)
            t.player_blinker = if (k / 10) % 2 == 0 { blinker } else { 0 };
            if !t.cars.iter().any(|c| c.state.lane == 0 && c.state.s < 45.0) {
                next += 1;
                car(&mut t, &f, 0, 2.0, next, 12.0);
            }
            t.tick(DT, Some(bus));
            let time = k as f32 * DT;
            for c in &t.cars {
                brake = brake.min(c.state.acc);
                if first.is_none() && c.state.lane == 0 && c.state.s > 150.0 && c.state.speed < 0.3
                {
                    first = Some(time);
                }
            }
        }
        (first, brake, t)
    }

    #[test]
    fn a_bus_that_has_waited_long_is_let_go() {
        let (first, brake, _) = at_the_mouth(2, 40.0, false);
        let first = first.expect("somebody lets it go");
        assert!((LETS_GO_AFTER..32.0).contains(&first), "after {first:.1} s");
        assert!(brake > -4.0, "nobody brakes hard for it: {brake:.1} m/s²");
    }

    #[test]
    fn nobody_stops_for_a_bus_that_does_not_indicate_or_has_a_red_light() {
        assert_eq!(at_the_mouth(0, 40.0, false).0, None);
        assert_eq!(at_the_mouth(3, 40.0, false).0, None, "hazards");
    }

    #[test]
    fn the_traffic_drives_on_past_a_bus_that_does_not_go() {
        let (first, _, t) = at_the_mouth(2, 60.0, false);
        let first = first.unwrap();
        // (stood for `STANDS_FOR` s, then left alone for `ASKS_AGAIN` s)
        assert!(first < 60.0 - STANDS_FOR - 10.0);
        let near = t
            .cars
            .iter()
            .filter(|c| c.state.lane <= 1 && c.state.s > 100.0);
        assert!(
            near.clone().all(|c| c.state.speed > 3.0),
            "the road moves again"
        );
        assert!(t.way_users[0].asks == 0.0);
    }

    #[test]
    fn once_let_go_it_is_let_through() {
        let mut w = PlayerWait::default();
        assert_eq!(w.signal(2, DT), 2);
        for _ in 0..200 {
            w.step(DT, 0.0, true, false);
        }
        assert!(w.step(DT, 0.0, true, true) > 9.0);
        // it moves off: no longer at the line, the indicator cancelled, still let through
        for k in 0..100 {
            w.signal(0, DT);
            assert!(w.step(DT, 4.0, false, false) > 0.0, "after {k}");
        }
        for _ in 0..200 {
            w.step(DT, 6.0, false, false);
        }
        assert_eq!(w.step(DT, 0.0, false, false), 0.0);
        // one that moves off without having been let go asks for nothing
        for _ in 0..200 {
            w.signal(1, DT);
            w.step(DT, 0.0, true, false);
        }
        assert_eq!(w.step(DT, 1.0, true, false), 0.0);
    }
}
