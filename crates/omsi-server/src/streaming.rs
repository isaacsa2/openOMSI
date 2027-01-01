//! Interest-based CPU tile selection for the experimental headless host.
//!
//! Prefer the tiles under connected players, then nearby neighborhoods,
//! without dropping the initial map entrypoint area. This is a bounded
//! selection policy; unloading world entities and AI remains separate work.

use omsi_map::global::GlobalCfg;
use std::collections::BTreeSet;

pub const STREAM_TILE_LIMIT: usize = 192;
/// Until entity-aware unloading can retire old lane indices, bound total
/// populated tiles instead of accumulating the entire map indefinitely.
/// (Their lanes and stops. The ground, far bigger, comes and goes: [`ground_tiles`].)
pub const MAX_POPULATED_TILES: usize = 512;
/// The most tiles whose ground is laid again at once.
const GROUND_BATCH: usize = 8;
pub const STREAM_NEIGHBOR_RADIUS: i32 = 2;

/// Request only unloaded tiles, keeping the player's prioritized order and
/// the global retained-memory budget. A stopped worker must never silently
/// receive more lanes than the CPU world can retain.
pub fn populated_new_tiles(
    desired: &[(i32, i32)],
    loaded: &BTreeSet<(i32, i32)>,
    limit: usize,
) -> Vec<(i32, i32)> {
    let budget = limit.saturating_sub(loaded.len());
    let mut selected = BTreeSet::new();
    desired
        .iter()
        .copied()
        .filter(|key| !loaded.contains(key) && selected.insert(*key))
        .take(budget)
        .collect()
}

/// The tiles that have their ground (road surfaces and wheel meshes, megabytes a tile) once
/// the populated ones of `desired` have theirs. What is laid next to those stays, so that
/// driving to and fro over a tile's edge reads nothing anew; the rest goes. None: nothing is
/// missing.
pub fn ground_tiles(
    desired: &[(i32, i32)],
    populated: &BTreeSet<(i32, i32)>,
    laid: &BTreeSet<(i32, i32)>,
) -> Option<BTreeSet<(i32, i32)>> {
    let mut ground: BTreeSet<_> = desired
        .iter()
        .copied()
        .filter(|key| populated.contains(key))
        .collect();
    if ground.is_subset(laid) {
        return None;
    }
    let beside: Vec<_> = laid
        .iter()
        .copied()
        .filter(|&(x, y)| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| ground.contains(&(x.saturating_add(dx), y.saturating_add(dy))))
            })
        })
        .collect();
    ground.extend(beside);
    Some(ground)
}

pub fn interest_tiles(
    global: &GlobalCfg,
    initial: &[(i32, i32)],
    player_positions: &[(f64, f64)],
    limit: usize,
) -> Vec<(i32, i32)> {
    if limit == 0 {
        return Vec::new();
    }
    let known: BTreeSet<_> = global.tiles.iter().map(|tile| (tile.x, tile.y)).collect();
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    let mut add = |key: (i32, i32)| {
        if selected.len() < limit && known.contains(&key) && seen.insert(key) {
            selected.push(key);
        }
    };
    let centers: Vec<_> = player_positions
        .iter()
        .filter(|(x, y)| x.is_finite() && y.is_finite() && x.abs() <= 1.0e8 && y.abs() <= 1.0e8)
        .map(|&(x, y)| omsi_map::world_to_tile_local(x, y).0)
        .filter(|key| known.contains(key))
        .collect();

    // Never let a distant player lose their own tile to the initial 64.
    for &center in &centers {
        add(center);
    }
    // The original spawn neighborhood stays present for late joiners.
    for &key in initial {
        add(key);
    }
    // Expand one ring at a time across all players: a crowded server must
    // not allocate the entire tile budget to its first connected player.
    for radius in 1..=STREAM_NEIGHBOR_RADIUS {
        for &(cx, cy) in &centers {
            for dx in -radius..=radius {
                for dy in -radius..=radius {
                    if dx.abs().max(dy.abs()) != radius {
                        continue;
                    }
                    if let (Some(x), Some(y)) = (cx.checked_add(dx), cy.checked_add(dy)) {
                        add((x, y));
                    }
                }
            }
        }
    }
    selected
}

/// Completed CPU map snapshot for the free-roam host. Loading is never
/// performed on the network tick thread.
pub struct StreamUpdate {
    pub keys: Vec<(i32, i32)>,
    pub signals: crate::signals::SignalNetwork,
    pub surfaces: crate::surfaces::SurfaceCounts,
    pub collisions: crate::collision::CollisionCounts,
}

/// Swap the completed lane/signal snapshot on the simulation thread without
/// restarting the LAN session or resetting the other connected drivers.
pub fn apply_free_roam_update(
    sim: &mut crate::simulation::CpuSimulation,
    root: &std::path::Path,
    density: &[(f32, f32)],
    update: StreamUpdate,
) -> Vec<(i32, i32)> {
    let old_clocks: Vec<_> = sim
        .traffic
        .controller_of_object
        .iter()
        .filter_map(|(object, slot)| {
            sim.traffic
                .lights
                .get(*slot)
                .map(|ctl| (*object, ctl.time, ctl.held))
        })
        .collect();
    let random = omsi_sim::ai_traffic::setup::RandomTypes {
        types: Vec::new(),
        groups: Vec::new(),
        group_curves: false,
        group_uvg: Vec::new(),
        uvg_defaults: Vec::new(),
    };
    let mut next_traffic = crate::traffic::assemble(
        root,
        update.signals.network,
        random,
        density.to_vec(),
        update.keys.clone(),
        0,
    );
    next_traffic.laws = sim.traffic.laws.clone();
    next_traffic.back_out = sim.traffic.back_out.clone();
    next_traffic.lights = update.signals.controllers;
    next_traffic.controller_of_object = update.signals.controller_of_object;
    next_traffic.day_time = sim.traffic.day_time;
    next_traffic.time_scale = sim.traffic.time_scale;
    for (object, time, held) in old_clocks {
        // (the same moment, carried over from the old network: nothing late to make up)
        next_traffic.set_light_state(object, time, held, 0.0);
    }
    sim.traffic = next_traffic;
    log::info!(
        "native tile stream: {} active tiles, {} road lanes, {} wheel meshes, {} boxes and {} collision meshes, {} pending surfaces",
        update.keys.len(),
        sim.traffic.net.lanes.len(),
        update.surfaces.wheel_meshes,
        update.collisions.static_boxes,
        update.collisions.static_meshes,
        update.surfaces.pending_scenery_surfaces
    );
    update.keys
}

/// Append CPU map tiles without renumbering lanes already referenced by AI
/// routes, scheduled buses, pedestrian paths or light programs. Unlike the
/// free-roam relay, a populated region never replaces the entire network.
pub fn apply_populated_update(
    sim: &mut crate::simulation::CpuSimulation,
    update: StreamUpdate,
) -> Vec<(i32, i32)> {
    let mut signals = update.signals;
    let mut controllers: Vec<_> = signals.controllers.drain(..).map(Some).collect();
    let mut slots = vec![None; controllers.len()];
    let mut definitions: Vec<_> = signals.controller_of_object.into_iter().collect();
    definitions.sort_by_key(|(object, local)| (*local, *object));

    for (object, local) in definitions {
        if local >= controllers.len() {
            continue;
        }
        let global = if let Some(&existing) = sim.traffic.controller_of_object.get(&object) {
            existing
        } else {
            let Some(controller) = controllers[local].take() else {
                continue;
            };
            let index = sim.traffic.lights.len();
            sim.traffic
                .light_prev
                .push(vec![-100; controller.lights.len()]);
            sim.traffic.lights.push(controller);
            sim.traffic.controller_of_object.insert(object, index);
            index
        };
        slots[local] = Some(global);
    }
    for lane in &mut signals.network.lanes {
        if let Some((controller, light)) = lane.traffic_light {
            lane.traffic_light = slots
                .get(controller)
                .and_then(|slot| *slot)
                .map(|global| (global, light));
        }
    }
    let range = sim
        .traffic
        .net
        .extend(signals.network.lanes, omsi_sim::traffic::LINK_TOLERANCE);
    sim.traffic.lanes_added(range.clone());
    sim.traffic.net.tiles_loaded(&update.keys);
    for &key in &update.keys {
        sim.traffic.lane_tiles.insert(key);
    }
    sim.traffic.lanes_generation = sim.traffic.lanes_generation.wrapping_add(1);
    log::info!(
        "native populated tile stream: {} more tiles, {} added lanes ({} total), {} live AI vehicles and {} pedestrians; existing routes retained",
        update.keys.len(),
        range.len(),
        sim.traffic.net.lanes.len(),
        sim.traffic.cars.len(),
        sim.people.people.len()
    );
    update.keys
}

/// The tiles to read, and for a populated world those that have their ground from then on.
struct Request {
    keys: Vec<(i32, i32)>,
    ground: BTreeSet<(i32, i32)>,
}

pub struct StreamWorker {
    requests: std::sync::mpsc::Sender<Request>,
    results: std::sync::mpsc::Receiver<Option<StreamUpdate>>,
    worker: std::thread::JoinHandle<()>,
    /// The ground last asked for (a populated world's).
    laid: BTreeSet<(i32, i32)>,
}

impl StreamWorker {
    /// Own the mutable CPU map on a separate thread. Shared WorldCell data is
    /// published via immutable snapshots and read by the running simulation.
    /// The restricted relay has no server-owned AI, so old entities cannot
    /// retain lane or surface references during a region replacement.
    pub fn start(world: crate::world::HostWorld) -> std::io::Result<Self> {
        Self::start_mode(world, false, Vec::new())
    }

    /// The renderer-free AI host may add new regions but must never replace the lane
    /// network out from beneath running scripts. The ground far from every player goes: an AI
    /// vehicle there stands on the terrain or keeps its lane's height.
    pub fn start_populated(
        world: crate::world::HostWorld,
        initial: Vec<(i32, i32)>,
    ) -> std::io::Result<Self> {
        Self::start_mode(world, true, initial)
    }

    fn start_mode(
        mut world: crate::world::HostWorld,
        populated: bool,
        initial: Vec<(i32, i32)>,
    ) -> std::io::Result<Self> {
        let (requests, pending) = std::sync::mpsc::channel::<Request>();
        let (complete, results) = std::sync::mpsc::channel();
        let laid = initial.iter().copied().collect();
        let worker = std::thread::Builder::new()
            .name("omsi-cpu-tile-stream".into())
            .spawn(move || {
                let mut retained: BTreeSet<_> = initial.into_iter().collect();
                while let Ok(Request {
                    keys: requested,
                    ground,
                }) = pending.recv()
                {
                    // In simulated mode the thread only parses new tiles.
                    // Older map regions stay attached to live AI route indices.
                    let keys: Vec<_> = if populated {
                        requested
                            .into_iter()
                            .filter(|key| retained.insert(*key))
                            .collect()
                    } else {
                        requested
                    };
                    if populated {
                        // (back where a player was before: only the ground went. A few
                        // tiles at a time, each is at its biggest while it is laid)
                        let mut back = world.keep_surfaces(&ground);
                        back.retain(|key| !keys.contains(key));
                        for some in back.chunks(GROUND_BATCH) {
                            world.install_spline_ground_surfaces(some);
                        }
                    }
                    if keys.is_empty() {
                        if complete.send(None).is_err() {
                            break;
                        }
                        continue;
                    }
                    let signals = world.network_with_traffic_lights(&keys);
                    if signals.network.lanes.is_empty() && !populated {
                        log::warn!("native tile stream: no road lanes in the selected region");
                        if complete.send(None).is_err() {
                            break;
                        }
                        continue;
                    }
                    let surfaces = world.install_spline_ground_surfaces(&keys);
                    let collisions = if populated {
                        // Both functions REPLACE a complete map-wide list.
                        // Rebuild from the cumulative keys, never from just
                        // the incremental request, or old waiting places and
                        // collision obstacles would disappear mid-session.
                        let all: Vec<_> = retained.iter().copied().collect();
                        world.install_stop_lists(&all);
                        let all_lanes = world.network_for_tiles(&all);
                        world.install_static_box_collisions(&all, &all_lanes.lanes)
                    } else {
                        world.install_stop_lists(&keys);
                        let collision =
                            world.install_static_box_collisions(&keys, &signals.network.lanes);
                        world.prune_streamed_ground(&keys);
                        collision
                    };
                    if complete
                        .send(Some(StreamUpdate {
                            keys,
                            signals,
                            surfaces,
                            collisions,
                        }))
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            requests,
            results,
            worker,
            laid,
        })
    }

    pub fn request(&self, keys: Vec<(i32, i32)>) -> bool {
        let ground = BTreeSet::new();
        self.requests.send(Request { keys, ground }).is_ok()
    }

    /// Ask for what a populated world lacks around the players: the `new` tiles, and the
    /// ground of the `desired` ones where it went (`current`: the populated tiles). None:
    /// nothing is missing. Some(false): the worker is gone.
    pub fn request_populated(
        &mut self,
        desired: &[(i32, i32)],
        current: &BTreeSet<(i32, i32)>,
        new: Vec<(i32, i32)>,
    ) -> Option<bool> {
        let populated = current.iter().chain(&new).copied().collect();
        let ground = ground_tiles(desired, &populated, &self.laid)?;
        self.laid = ground.clone();
        Some(self.requests.send(Request { keys: new, ground }).is_ok())
    }

    /// Ok(None) means the worker rejected the requested region; Empty means
    /// still processing; Disconnected is fatal to future map streaming.
    pub fn poll(&self) -> Result<Option<StreamUpdate>, std::sync::mpsc::TryRecvError> {
        self.results.try_recv()
    }

    pub fn stop(self) {
        let Self {
            requests,
            results: _,
            worker,
            laid: _,
        } = self;
        drop(requests);
        if worker.join().is_err() {
            log::warn!("native tile stream worker panicked while shutting down");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use omsi_map::global::MapTileRef;

    fn fixture() -> GlobalCfg {
        let mut global = GlobalCfg::default();
        for x in 0..20 {
            for y in 0..20 {
                global.tiles.push(MapTileRef {
                    x,
                    y,
                    ..Default::default()
                });
            }
        }
        global
    }

    #[test]
    fn populated_tiles_stop_at_the_retained_memory_budget() {
        let current = BTreeSet::from([(0, 0), (1, 0), (2, 0)]);
        let desired = [(0, 0), (5, 0), (5, 0), (6, 0), (7, 0), (8, 0)];
        assert_eq!(
            populated_new_tiles(&desired, &current, 5),
            vec![(5, 0), (6, 0)],
        );
        assert!(populated_new_tiles(&desired, &current, 2).is_empty());
        assert!(populated_new_tiles(&desired, &current, 3).is_empty());
        assert_eq!(
            populated_new_tiles(&desired, &current, MAX_POPULATED_TILES).len(),
            4
        );
    }

    #[test]
    fn ground_far_from_every_player_goes_and_comes_back_with_one() {
        let block = |x0: i32| -> Vec<(i32, i32)> {
            (x0..x0 + 5)
                .flat_map(|x| (0..5).map(move |y| (x, y)))
                .collect()
        };
        let set = |keys: Vec<(i32, i32)>| keys.into_iter().collect::<BTreeSet<_>>();
        let populated = set((0..100).flat_map(|x| (0..5).map(move |y| (x, y))).collect());
        let laid = set(block(0));
        assert_eq!(ground_tiles(&block(0), &populated, &laid), None);
        // one tile on: the row left behind stays, and so nothing is read on the way back
        let on = ground_tiles(&block(1), &populated, &laid).unwrap();
        assert_eq!(on, &laid | &set(block(1)));
        assert_eq!(ground_tiles(&block(0), &populated, &on), None);
        // far away: the old ground goes, and is asked for again with a player there
        let far = ground_tiles(&block(50), &populated, &on).unwrap();
        assert_eq!(far, set(block(50)));
        let back = ground_tiles(&block(0), &populated, &far);
        assert_eq!(back, Some(laid.clone()));
        // a tile past `MAX_POPULATED_TILES` never counts as missing
        assert_eq!(ground_tiles(&[(900, 0)], &populated, &laid), None);
    }

    #[test]
    fn worker_builds_a_distant_drivable_cpu_region_without_a_renderer() {
        use std::fs;
        use std::time::{Duration, Instant};
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("omsi-stream-{}-{stamp}", std::process::id()));
        let map_dir = root.join("Maps/Fixture");
        fs::create_dir_all(&map_dir).unwrap();
        fs::create_dir_all(root.join("Splines")).unwrap();
        fs::write(
            map_dir.join("global.cfg"),
            "[name]\nStreaming Fixture\n[map]\n0\n0\ntile_0_0.map\n[map]\n20\n0\ntile_20_0.map\n",
        )
        .unwrap();
        let tile = "[version]\n10\n[spline]\n0\nSplines/smoke.sli\n101\n-1\n10\n0\n10\n0\n40\n0\n0\n0\n0\n0\n0\n";
        fs::write(map_dir.join("tile_0_0.map"), tile).unwrap();
        fs::write(map_dir.join("tile_20_0.map"), tile).unwrap();
        fs::write(
            root.join("Splines/smoke.sli"),
            "[length]\n40\n[texture]\nroad.bmp\n[profile]\n0\n[profilepnt]\n-1.5\n0\n0\n1\n[profilepnt]\n1.5\n0\n1\n1\n[path]\n0\n0\n0\n3\n0\n",
        )
        .unwrap();
        omsi_cfg::add_content_root(root.clone());
        let world =
            crate::world::HostWorld::open(&root, &map_dir.join("global.cfg"), 19890530).unwrap();
        let worker = StreamWorker::start(world).unwrap();
        assert!(worker.request(vec![(20, 0)]));
        let until = Instant::now() + Duration::from_secs(30);
        let mut streamed = false;
        while Instant::now() < until {
            match worker.poll() {
                Ok(Some(update)) => {
                    assert_eq!(update.keys, vec![(20, 0)]);
                    assert!(
                        !update.signals.network.lanes.is_empty(),
                        "remote tile must have CPU road lanes"
                    );
                    assert_eq!(update.surfaces.target_tiles, 1);
                    streamed = true;
                    break;
                }
                Ok(None) => panic!("stream worker rejected a valid road tile"),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => panic!("stream worker disconnected: {error}"),
            }
        }
        worker.stop();

        // a populated world: a player goes to the far tile and comes back
        let wait = |worker: &StreamWorker| {
            while Instant::now() < until {
                match worker.poll() {
                    Ok(update) => return update.map(|u| u.keys),
                    Err(_) => std::thread::sleep(Duration::from_millis(20)),
                }
            }
            panic!("the worker did not answer")
        };
        let (here, there) = ((0, 0), (20, 0));
        let mut world =
            crate::world::HostWorld::open(&root, &map_dir.join("global.cfg"), 19890530).unwrap();
        world.install_spline_ground_surfaces(&[here]);
        let data = world.data.clone();
        let laid = || -> Vec<_> { data.peek().ground.surfaces.keys().copied().collect() };
        let mut worker = StreamWorker::start_populated(world, vec![here]).unwrap();
        let mut populated = BTreeSet::from([here]);
        let asked = worker.request_populated(&[there], &populated, vec![there]);
        assert_eq!(asked, Some(true));
        assert_eq!(wait(&worker), Some(vec![there]));
        assert_eq!(laid(), [there], "the ground nobody is on goes");
        populated.insert(there);
        let asked = worker.request_populated(&[here], &populated, Vec::new());
        assert_eq!(asked, Some(true));
        assert_eq!(wait(&worker), None, "its lanes are not added twice");
        assert_eq!(laid(), [here]);
        let asked = worker.request_populated(&[here], &populated, Vec::new());
        assert_eq!(asked, None);
        worker.stop();
        omsi_cfg::remove_content_root(&root);
        fs::remove_dir_all(&root).unwrap();
        assert!(
            streamed,
            "worker did not return the distant CPU map snapshot"
        );
    }

    #[test]
    fn remote_driver_gets_their_tile_and_neighbors_not_just_spawn_area() {
        let global = fixture();
        let edge = omsi_map::tile_size();
        let selected = interest_tiles(
            &global,
            &[(0, 0), (1, 0)],
            &[(15.5 * edge, 15.5 * edge)],
            40,
        );
        assert_eq!(&selected[..3], &[(15, 15), (0, 0), (1, 0)]);
        assert!(selected.contains(&(14, 15)));
        assert!(selected.contains(&(16, 16)));
        assert_eq!(
            selected.len(),
            selected.iter().copied().collect::<BTreeSet<_>>().len()
        );
    }

    #[test]
    fn preserve_all_player_centers_before_the_small_tile_budget() {
        let global = fixture();
        let edge = omsi_map::tile_size();
        let selected = interest_tiles(
            &global,
            &[(0, 0), (1, 0)],
            &[(2.5 * edge, 2.5 * edge), (17.5 * edge, 17.5 * edge)],
            2,
        );
        assert_eq!(selected, vec![(2, 2), (17, 17)]);
    }

    #[test]
    fn invalid_and_outside_coordinates_never_expand_the_world() {
        let global = fixture();
        let selected = interest_tiles(
            &global,
            &[(0, 0), (1, 0)],
            &[(f64::NAN, 0.0), (f64::INFINITY, 0.0), (1.0e9, 0.0)],
            STREAM_TILE_LIMIT,
        );
        assert_eq!(selected, vec![(0, 0), (1, 0)]);
    }

    #[test]
    fn valid_clients_fairly_share_one_ring_when_the_budget_is_tight() {
        let global = fixture();
        let edge = omsi_map::tile_size();
        let selected = interest_tiles(
            &global,
            &[],
            &[(5.5 * edge, 5.5 * edge), (14.5 * edge, 14.5 * edge)],
            6,
        );
        assert_eq!(&selected[..2], &[(5, 5), (14, 14)]);
        assert!(
            selected
                .iter()
                .any(|&(x, y)| x.abs_diff(5) == 1 || y.abs_diff(5) == 1)
        );
    }
}
