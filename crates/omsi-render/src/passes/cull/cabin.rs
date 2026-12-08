//! Experimental, deliberately narrow software occlusion proof for the main cab view.
//! No delayed GPU result, guessed opaque box, or asset-name heuristic is used.

use super::*;
use glam::Vec2;

const MAX_OCCLUDERS: usize = 48;
const MAX_CANDIDATES: usize = 256;
const DEPTH_MARGIN: f32 = 0.15;
const EDGE_MARGIN: f32 = 0.003;

#[derive(Clone, Copy)]
struct Occluder {
    owner: usize,
    points: [Vec2; 3],
    far: f32,
    area: f32,
}

fn project(p: Vec3, fr: &Frustum, near: f32, far: f32) -> Option<Vec2> {
    let depth = -p.z;
    if !p.is_finite() || depth <= near + DEPTH_MARGIN || depth >= far {
        return None;
    }
    let uv = Vec2::new(p.x / (depth * fr.tan_x), p.y / (depth * fr.tan_y));
    uv.is_finite().then_some(uv)
}

fn covers(tri: &Occluder, point: Vec2) -> bool {
    (0..3).all(|k| {
        let a = tri.points[k];
        let edge = tri.points[(k + 1) % 3] - a;
        edge.perp_dot(point - a) * tri.area.signum() > EDGE_MARGIN * edge.length()
    })
}

fn ordinary(scene: &Scene, inst: &Instance) -> bool {
    inst.vehicle_part()
        && !inst.ordered
        && !inst.decal
        && !inst.presurface
        && !inst.surface_bias
        && !inst.ground_layer
        && inst.render_phase == RenderPhase::Normal
        && inst.slot_levels.iter().all(|&level| level == 0)
        && scene.meshes[inst.mesh].pose == 0
        && scene.meshes[inst.mesh].ranges.iter().all(|&(_, _, slot)| {
            let id = inst.materials.get(slot as usize).copied().unwrap_or(0);
            scene.materials.get(id).is_some_and(|m| {
                m.alpha == AlphaMode::Opaque
                    && !m.no_z_check
                    && !m.no_z_write
                    && m.z_bias == 0
                    && m.transmap.is_none()
                    && m.envmap.is_none()
                    && m.uniform.flags[0] < 0.5
                    && m.uniform.sway[0] == 0.0
                    && m.color[3] >= 1.0
            })
        })
}

pub(super) fn cull(
    scene: &Scene,
    f: &FrameCtx,
    fr: &Frustum,
    visible: &mut Vec<(usize, f32, bool)>,
) -> usize {
    let Some((origin, _, _)) = f.lighting.inside else {
        return 0;
    };
    if !fr.tan_x.is_finite() || !fr.tan_y.is_finite() || fr.tan_x <= 0.0 || fr.tan_y <= 0.0 {
        return 0;
    }
    let near = f.camera.near;
    let far = f.camera.far;
    let candidates: Vec<usize> = visible
        .iter()
        .filter_map(|&(i, _, _)| {
            let inst = &scene.instances[i];
            ((inst.origin - origin).length_squared() < 0.01 && ordinary(scene, inst)).then_some(i)
        })
        .take(MAX_CANDIDATES)
        .collect();
    let view_point = |inst: &Instance, p: Vec3| {
        let relative = (inst.origin - scene.render_origin).as_vec3();
        fr.view.transform_point3(inst.transform.transform_point3(p) + relative)
    };
    let mut occluders: Vec<Occluder> = Vec::new();
    for &i in &candidates {
        let inst = &scene.instances[i];
        for &(_, triangle) in &scene.meshes[inst.mesh].cabin_occluders {
            let p = triangle.map(|p| view_point(inst, p));
            let [Some(a), Some(b), Some(c)] = p.map(|p| project(p, fr, near, far)) else {
                continue;
            };
            let area = (b - a).perp_dot(c - a);
            // Screen clockwise is negative in the up-positive coordinates used here.
            if area.abs() < 0.002 || (culls_back_faces(scene, inst) && area >= 0.0) {
                continue;
            }
            if occluders.len() == MAX_OCCLUDERS
                && area.abs() <= occluders[MAX_OCCLUDERS - 1].area.abs()
            {
                continue;
            }
            occluders.push(Occluder {
                owner: i,
                points: [a, b, c],
                far: p.iter().map(|p| -p.z).fold(0.0, f32::max),
                area,
            });
            occluders.sort_unstable_by(|a, b| b.area.abs().total_cmp(&a.area.abs()));
            occluders.truncate(MAX_OCCLUDERS);
        }
    }
    let mut hidden = std::collections::HashSet::new();
    for i in candidates {
        // Never remove an occluder, so the proof does not depend on another omitted draw.
        if occluders.iter().any(|o| o.owner == i) {
            continue;
        }
        let inst = &scene.instances[i];
        let mesh = &scene.meshes[inst.mesh];
        let h = mesh.bounds_half_extents;
        if !h.is_finite() || h.max_element() <= 0.0 {
            continue;
        }
        let corners: [Vec3; 8] = std::array::from_fn(|k| {
            let s = Vec3::new(
                if k & 1 == 0 { -1.0 } else { 1.0 },
                if k & 2 == 0 { -1.0 } else { 1.0 },
                if k & 4 == 0 { -1.0 } else { 1.0 },
            );
            view_point(inst, mesh.bounds_center + s * h)
        });
        let points = corners.map(|p| project(p, fr, near, far));
        if points.iter().any(Option::is_none) {
            continue;
        }
        let nearest = corners.iter().map(|p| -p.z).fold(f32::INFINITY, f32::min);
        if occluders.iter().any(|o| {
            nearest > o.far + DEPTH_MARGIN
                && points.iter().flatten().all(|&p| covers(o, p))
        }) {
            hidden.insert(i);
        }
    }
    let before = visible.len();
    visible.retain(|(i, _, _)| !hidden.contains(i));
    before - visible.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_points_strictly_inside_real_triangle_are_covered() {
        let tri = Occluder {
            owner: 0,
            points: [Vec2::ZERO, Vec2::X, Vec2::Y],
            far: 1.0,
            area: 1.0,
        };
        assert!(covers(&tri, Vec2::splat(0.2)));
        assert!(!covers(&tri, Vec2::splat(0.8)));
        assert!(!covers(&tri, Vec2::ZERO));
        assert!(!covers(&tri, Vec2::new(0.001, 0.2)));
        let reversed = Occluder {
            points: [Vec2::ZERO, Vec2::Y, Vec2::X],
            area: -1.0,
            ..tri
        };
        assert!(covers(&reversed, Vec2::splat(0.2)));
    }
}
