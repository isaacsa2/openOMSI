//! Timetable buses backing out of dead-end bays.
//!
//! OMSI's AI cannot reverse, so a map with nose-in terminal bays lays the trip's track as a
//! turn of a few metres at the far end of the bay, and the bus spins round on it. A map that
//! has `ai_back_out.cfg` in its folder has such a bus back out instead: it reverses along
//! the lanes that lead into the bay, past the fork, and drives forward onto its trip's way.
//! Maps without the file are not changed.

use super::*;
use crate::traffic::wrap_deg;
use std::path::Path;

pub const FILE: &str = "ai_back_out.cfg";
/// How far on from the fork the way back to the trip's route is looked for (m).
const REJOIN_REACH: f32 = 150.0;
/// Bounds of both searches of the lane graph.
const SEARCH: usize = 512;
const GAIN: f32 = 0.8;

/// `ai_back_out.cfg`: `key = value` lines, `#` starts a comment.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// `speed`: how fast it backs (m/s).
    pub speed: f32,
    /// `turn_degrees` within `turn_metres` of the track is a turn a bus cannot drive.
    pub turn_degrees: f32,
    pub turn_metres: f32,
    /// `look_ahead`: how far ahead of a standing bus such a turn is looked for (m).
    pub look_ahead: f32,
    /// `max_distance`: the furthest it backs (m).
    pub max_distance: f32,
    /// `margin`: how far short of the fork its origin stops (m).
    pub margin: f32,
    /// `ignore_stops`: map object ids of stops it never backs out from, comma separated.
    pub ignore_stops: Vec<i64>,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            speed: 1.2,
            turn_degrees: 150.0,
            turn_metres: 12.0,
            look_ahead: 25.0,
            max_distance: 60.0,
            margin: 1.0,
            ignore_stops: Vec::new(),
        }
    }
}

impl Config {
    /// The map's file, None without one.
    pub fn load(map_dir: &Path) -> Option<Config> {
        let bytes = std::fs::read(map_dir.join(FILE)).ok()?;
        Some(Config::parse(&String::from_utf8_lossy(&bytes)))
    }

    /// A line it cannot read keeps the default.
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if key == "ignore_stops" {
                c.ignore_stops = value
                    .split(',')
                    .filter_map(|v| v.trim().parse().ok())
                    .collect();
                continue;
            }
            let number = value.parse::<f32>().ok();
            let Some(v) = number.filter(|v| v.is_finite() && *v >= 0.0) else {
                continue;
            };
            match key {
                "speed" => c.speed = v.clamp(0.3, 2.0),
                "turn_degrees" => c.turn_degrees = v.clamp(90.0, 180.0),
                "turn_metres" => c.turn_metres = v.clamp(3.0, 40.0),
                "look_ahead" => c.look_ahead = v.min(100.0),
                "max_distance" => c.max_distance = v.min(200.0),
                "margin" => c.margin = v.min(20.0),
                _ => {}
            }
        }
        c
    }
}

/// A bus backing out: the lanes it reverses over, in driving order, the fork's first.
#[derive(Debug, Clone)]
pub struct Maneuver {
    lanes: Vec<usize>,
    at: usize,
    /// Distance left to back (m).
    left: f32,
    /// The way it drives off on, from the fork's lane.
    route: Vec<usize>,
}

#[derive(Debug)]
struct Plan {
    maneuver: Maneuver,
    /// A place `k` of the old route is `k - old + new` of the new one.
    old: usize,
    new: usize,
}

/// The first turn too tight to drive in `route` from `s` on its lane `from`: how far on it
/// is done (m) and the place in the route of the lane it ends on.
fn tight_turn(
    net: &Network,
    route: &[usize],
    from: usize,
    s: f32,
    reach: f32,
    c: &Config,
) -> Option<(f32, usize)> {
    let mut samples: std::collections::VecDeque<(f32, f32)> = Default::default();
    let (mut d, mut sum, mut last) = (0.0f32, 0.0f32, None::<f32>);
    let mut u = s;
    for (k, &l) in route.iter().enumerate().skip(from) {
        let lane = net.lanes.get(l)?;
        while u <= lane.length() {
            let h = lane.at(u).1;
            let turned = last.map_or(0.0, |p| wrap_deg(h - p));
            last = Some(h);
            samples.push_back((d, turned));
            sum += turned;
            while samples.front().is_some_and(|f| d - f.0 > c.turn_metres) {
                sum -= samples.pop_front().map_or(0.0, |f| f.1);
            }
            if sum.abs() >= c.turn_degrees {
                return Some((d, k));
            }
            if d > reach {
                return None;
            }
            u += 0.5;
            d += 0.5;
        }
        u -= lane.length();
    }
    None
}

/// The shortest way from the fork lane `from` to a lane of `route` past place `after`,
/// not by way of `avoid`: the lanes after `from` up to the one before it, and its place.
fn rejoin(
    net: &Network,
    route: &[usize],
    after: usize,
    from: usize,
    avoid: &[usize],
) -> Option<(Vec<usize>, usize)> {
    let mut queue = std::collections::VecDeque::from([(from, Vec::new(), 0.0f32)]);
    for _ in 0..SEARCH {
        let (lane, path, run) = queue.pop_front()?;
        for &n in &net.lanes[lane].next {
            if avoid.contains(&n) || path.contains(&n) {
                continue;
            }
            if let Some(k) = route.iter().skip(after + 1).position(|&l| l == n) {
                return Some((path, after + 1 + k));
            }
            let run = run + net.lanes[n].length();
            if run <= REJOIN_REACH {
                let mut on = path.clone();
                on.push(n);
                queue.push_back((n, on, run));
            }
        }
    }
    None
}

/// How a bus at `s` on `route[at]` gets out of the tight turn ahead of it, if there is one.
fn plan(net: &Network, route: &[usize], at: usize, s: f32, c: &Config) -> Option<Plan> {
    let (_, turn_end) = tight_turn(net, route, at, s, c.look_ahead, c)?;
    let start = *route.get(at)?;
    // back over the lanes leading here, the nearest fork first
    let mut queue = vec![(vec![start], s)];
    let mut best: Option<(f32, Vec<usize>, Vec<usize>, usize)> = None;
    let mut seen = 0;
    while let Some((back, run)) = queue.pop() {
        for &p in net.prev.get(back[0])? {
            seen += 1;
            let lane = &net.lanes[p];
            if seen > SEARCH || lane.kind != LaneKind::Street || back.contains(&p) {
                continue;
            }
            let dist = run + c.margin.min(lane.length());
            if dist > c.max_distance || best.as_ref().is_some_and(|b| b.0 <= dist) {
                continue;
            }
            let mut lanes = vec![p];
            lanes.extend_from_slice(&back);
            match rejoin(net, route, turn_end, p, &back) {
                Some((way, k))
                    if tight_turn(net, &[&[p][..], &way[..]].concat(), 0, 0.0, REJOIN_REACH, c)
                        .is_none() =>
                {
                    best = Some((dist, lanes, way, k));
                }
                _ => queue.push((lanes, run + lane.length())),
            }
        }
    }
    let (left, lanes, way, old) = best?;
    let mut on = vec![lanes[0]];
    on.extend(way);
    let new = on.len();
    on.extend_from_slice(&route[old..]);
    Some(Plan {
        maneuver: Maneuver {
            at: lanes.len() - 1,
            lanes,
            left,
            route: on,
        },
        old,
        new,
    })
}

impl TrafficSim {
    /// Start backing out, for a standing timetable bus with a tight turn ahead and no stop
    /// left to serve before it.
    fn begin_back_out(&mut self, i: usize) {
        let Some(c) = &self.back_out else {
            return;
        };
        let car = &mut self.cars[i];
        let st = &car.state;
        let Some(bus) = car.bus.as_mut() else {
            return;
        };
        if bus.phase != super::bus_service::Phase::Running
            || st.speed > 0.3
            || st.change.is_some()
            || !car.vehicle.trailers.is_empty()
            || st.route.get(st.route_index) != Some(&st.lane)
        {
            return;
        }
        let Some(p) = plan(&self.net, &st.route, st.route_index, st.s, c) else {
            return;
        };
        // (a stop this side of the place it rejoins its route is still to be served)
        if bus
            .stops
            .front()
            .is_some_and(|s| s.ri < p.old || c.ignore_stops.contains(&s.id))
        {
            return;
        }
        for stop in bus.stops.iter_mut() {
            stop.ri = stop.ri - p.old + p.new;
        }
        bus.drop_berth();
        bus.pulling_out = false;
        let m = p.maneuver;
        let st = &mut car.state;
        st.route = m.lanes.clone();
        st.speed = 0.0;
        st.reverse_target = Some(c.speed);
        st.lateral = 0.0;
        st.lateral_target = 0.0;
        st.lateral_ramp = (0.0, 0.0, st.odometer, 0.0);
        car.body.place_on_way(MotionKind::Rail);
        car.back_out = Some(m);
        self.put_back_out(i, 0.0);
    }

    /// Put the planner `ds` metres further back on the lanes it reverses over.
    fn put_back_out(&mut self, i: usize, ds: f32) {
        let car = &mut self.cars[i];
        let Some(m) = car.back_out.as_mut() else {
            return;
        };
        let st = &mut car.state;
        st.s -= ds;
        while st.s < 0.0 && m.at > 0 {
            m.at -= 1;
            st.s += self.net.lanes[m.lanes[m.at]].length();
        }
        st.s = st.s.max(0.0);
        st.odometer -= ds;
        m.left -= ds;
        st.lane = m.lanes[m.at];
        st.route_index = m.at;
        st.prev_lane = match m.at {
            0 => self.net.prev[st.lane].first().copied(),
            k => Some(m.lanes[k - 1]),
        };
        st.planned_next = m.lanes.get(m.at + 1).copied();
        st.ahead = m.lanes.iter().skip(m.at + 2).copied().collect();
    }

    /// Whether somebody stands just behind car `i`.
    fn behind_taken(&self, i: usize, ts: &TickScene) -> bool {
        let car = &self.cars[i];
        let q = car.state.way_point(&self.net, -(car.state.rear + 1.5));
        let here = Obb::vehicle(q.truncate(), car.body.heading, 1.5, 1.5, 1.3);
        let level = |z: f64| (z - q.z).abs() <= BODY_LEVEL;
        self.reverse_obstacles(i, ts, car.state.length + 5.0)
            .iter()
            .any(|o| o.z0 <= q.z + 1.0 && q.z <= o.z1 && here.separation(o) < 0.3)
            || self.cars.iter().enumerate().any(|(j, o)| {
                j != i && level(o.vehicle.position.z) && {
                    let (f, r) = (o.state.front as f64, o.state.rear.abs() as f64);
                    let at = o.vehicle.position.truncate();
                    let other = Obb::vehicle(at, o.body.heading, f, r, o.half_width as f64);
                    here.separation(&other) < 0.3
                }
            })
    }

    /// One step of backing out; None for a car that is not doing it.
    pub(super) fn back_out_step(&mut self, i: usize, ts: &TickScene) -> Option<AiFrame> {
        if self.cars[i].back_out.is_none() {
            self.begin_back_out(i);
        }
        let left = self.cars[i].back_out.as_ref()?.left;
        let speed = self.back_out.as_ref().map_or(1.2, |c| c.speed);
        let v0 = self.cars[i].state.speed;
        let v = if self.behind_taken(i, ts) {
            0.0
        } else {
            speed
                .min(v0 + GAIN * ts.dt)
                .min((2.0 * GAIN * left.max(0.0)).sqrt().max(0.2))
        };
        self.put_back_out(i, (v * ts.dt).min(left.max(0.0)));
        let (day_time, night) = (self.day_time, self.night);
        let car = &mut self.cars[i];
        car.state.speed = v;
        car.state.braking = v < v0 - 1e-3 || v == 0.0;
        car.stopped = 0.0;
        car.progress = (car.state.odometer, 0.0);
        car.why = ("back out", 0.0);
        if car.back_out.as_ref().is_some_and(|m| m.left <= 1e-3) {
            let m = car.back_out.take()?;
            let behind = car.state.prev_lane;
            let s = car.state.s;
            car.state.set_route(&self.net, m.route, s);
            car.state.prev_lane = behind;
            car.state.speed = 0.0;
            car.state.reverse_target = None;
            car.body.place_on_way(MotionKind::Road);
        }
        car.vehicle.set_controls(crate::Controls {
            throttle: if v > v0 { 0.3 } else { 0.0 },
            brake: if car.state.braking { 0.5 } else { 0.0 },
            ..Default::default()
        });
        Some(AiFrame {
            speed: car.state.signed_speed(),
            odometer: car.state.odometer,
            steer_deg: 0.0,
            blinker: car.state.blinker,
            brake: car.state.braking,
            lights: night,
            high_beam: false,
            at_station: 0,
            at_station_side: 0.0,
            priority_warning: false,
            engine_off: car
                .bus
                .as_ref()
                .is_some_and(|b| !b.engine_running(day_time)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traffic::LaneBuilder;

    /// A road (0, 1) with a bay off its first lane: in (2), the turn at the end (3), out (4),
    /// which joins the road again (1).
    fn bay() -> Network {
        let lane = |h: f64, len: f64, r: f64| {
            LaneBuilder::arc(DVec3::ZERO, h, len, r, 0.0, LaneKind::Street, 3.0)
        };
        let mut net = Network {
            lanes: vec![
                lane(0.0, 20.0, 0.0),
                lane(0.0, 20.0, 0.0),
                lane(90.0, 15.0, 0.0),
                lane(90.0, std::f64::consts::PI * 1.5, -1.5),
                lane(270.0, 15.0, 0.0),
            ],
            ..Default::default()
        };
        for (a, b) in [(0, 1), (0, 2), (2, 3), (3, 4), (4, 1)] {
            net.lanes[a].next.push(b);
        }
        net.prev = vec![vec![], vec![0, 4], vec![0], vec![2], vec![3]];
        net
    }

    #[test]
    fn a_bus_in_a_dead_end_bay_backs_to_the_fork() {
        let net = bay();
        let c = Config::default();
        let p = plan(&net, &[2, 3, 4, 1], 0, 10.0, &c).expect("a way out");
        assert_eq!(p.maneuver.lanes, [0, 2]);
        assert_eq!(p.maneuver.route, [0, 1]);
        assert_eq!(p.maneuver.left, 11.0);
        assert_eq!((p.old, p.new), (3, 1));
        // (no turn ahead once it is out, and none for a plain road)
        assert!(plan(&net, &p.maneuver.route, 0, 19.0, &c).is_none());
        let short = Config {
            max_distance: 5.0,
            ..c
        };
        assert!(plan(&net, &[2, 3, 4, 1], 0, 10.0, &short).is_none());
    }

    #[test]
    fn the_file_overrides_the_defaults_line_by_line() {
        let text = "# x\nspeed = 9\nmargin=2 # m\nignore_stops = 4, 5\nlook_ahead = no\n";
        let c = Config::parse(text);
        assert_eq!((c.speed, c.margin, c.look_ahead), (2.0, 2.0, 25.0));
        assert_eq!(c.ignore_stops, [4, 5]);
    }
}
