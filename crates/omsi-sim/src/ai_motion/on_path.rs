//! OMSI 2's way of moving a road vehicle (`AiBody::on_path`, `AiRules::free_body` off).

use super::{AiBody, dir};
use glam::DVec3;

impl AiBody {
    /// On the way: the rotation point where the planner is, the heading along the chord to
    /// the point a wheelbase further on (where the front axle is), the wheels turned as far
    /// as the way bends between the two. Nothing lags or swings out: what the planner laid
    /// out - the lane, its change, the bay's offset - is where the body is.
    pub(super) fn track(&mut self, dt: f32, speed: f32, way: &dyn Fn(f32) -> DVec3) {
        let reach = self.wheelbase.max(1.0);
        let r = way(self.rot_long).truncate();
        let m = way(self.rot_long + 0.5 * reach).truncate();
        let f = way(self.rot_long + reach).truncate();
        let chord = f - r;
        let before = self.heading;
        if chord.length() > 1e-3 {
            self.heading = chord.x.atan2(chord.y).to_degrees().rem_euclid(360.0);
        }
        let turned = if self.started {
            (self.heading - before + 540.0).rem_euclid(360.0) - 180.0
        } else {
            0.0
        };
        let (u, w) = (m - r, f - m);
        let bend = (u.x * w.y - u.y * w.x).atan2(u.dot(w));
        // (curvature of the way, + = to the right as the steering is)
        let k = (-2.0 * bend / reach as f64) as f32;
        self.steer = (k * self.wheelbase).atan().to_degrees();
        self.steer_cmd = self.steer;
        self.moved = if self.started && dt > 0.0 {
            ((r - self.rear).dot(dir(self.heading)) as f32 / dt).max(0.0)
        } else {
            speed
        };
        self.yaw_rate = if dt > 0.0 {
            (turned.to_radians() / dt as f64) as f32
        } else {
            0.0
        };
        self.a_lat = speed * speed * k;
        self.rear = r;
        self.started = true;
        let o = self.rear - dir(self.heading) * self.rot_long as f64;
        self.position.x = o.x;
        self.position.y = o.y;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{bend, golf};
    use super::super::{AiBody, MotionKind, dir};

    /// Worst distance of the rotation point and of the front axle from the way through a
    /// junction turn of radius `r`, at `speed`, the body `on_path` or free.
    /// The third value is how far the heading is from the way's at the end (deg).
    fn turn_error(r: f64, speed: f32, on_path: bool) -> (f64, f64, f64) {
        let def = golf();
        let mut body = AiBody::new(&def, MotionKind::Road);
        let dt = 1.0 / 30.0;
        let mut s = 30.0f64;
        body.place(&|d| bend(r, s + d as f64), None, None, speed);
        body.on_path = on_path;
        let (mut rear_off, mut front_off) = (0.0f64, 0.0f64);
        for _ in 0..(40.0 / speed / dt) as usize {
            s += (speed * dt) as f64;
            let at = s;
            body.step(dt, speed, &|d| bend(r, at + d as f64), None, None);
            let rot = body.rot_long as f64;
            let rear = bend(r, at + rot).truncate();
            rear_off = rear_off.max((body.rear - rear).length());
            let front = body.rear + dir(body.heading) * body.wheelbase as f64;
            let on_way = (0..=200)
                .map(|k| bend(r, at + rot + k as f64 * 0.05).truncate())
                .map(|p| (p - front).length())
                .fold(f64::MAX, f64::min);
            front_off = front_off.max(on_way);
        }
        // the chord from the rotation point to the front axle on the circle
        let rot = body.rot_long as f64;
        let a = bend(r, s + rot).truncate();
        let b = bend(r, s + rot + body.wheelbase as f64).truncate();
        let want = (b - a).x.atan2((b - a).y).to_degrees();
        let off = ((body.heading - want + 540.0).rem_euclid(360.0) - 180.0).abs();
        (rear_off, front_off, off)
    }

    #[test]
    fn on_its_path_a_vehicle_takes_a_tight_turn_without_leaving_its_way() {
        // OMSI 2 moves an AI vehicle along its path: through a 6 m junction turn both its
        // rotation point and its front axle stay on the way, turned along it
        let (rear, front, heading_off) = turn_error(6.0, 5.0, true);
        assert!(rear < 0.01, "rotation point {rear} m off the way");
        assert!(front < 0.05, "front axle {front} m off the way");
        assert!(heading_off < 0.5, "heading {heading_off} deg off the way's");
        // the free body steered by pure pursuit cuts the same turn: that is what put the
        // traffic over the kerb at junctions
        let (free_rear, _, _) = turn_error(6.0, 5.0, false);
        assert!(
            free_rear > 5.0 * rear.max(0.01),
            "free body only {free_rear} m off"
        );
    }

    #[test]
    fn on_its_path_the_wheels_turn_as_the_way_bends() {
        let def = golf();
        let r = 12.0;
        let mut body = AiBody::new(&def, MotionKind::Road);
        body.on_path = true;
        let mut s = 70.0f64;
        body.place(&|d| bend(r, s + d as f64), None, None, 5.0);
        let dt = 1.0 / 30.0;
        for _ in 0..30 {
            s += 5.0 * dt as f64;
            let at = s;
            body.step(dt, 5.0, &|d| bend(r, at + d as f64), None, None);
        }
        // on the circle the wheel angle is the one of the bend, to the right, and the yaw
        // rate is speed over radius
        let want = (body.wheelbase / r as f32).atan().to_degrees();
        assert!(
            (body.steer - want).abs() < 0.5,
            "steer {} want {want}",
            body.steer
        );
        let yaw = body.yaw_rate.to_degrees();
        let want_yaw = (5.0 / r as f32).to_degrees();
        assert!(
            (yaw - want_yaw).abs() < 1.0,
            "yaw rate {yaw} want {want_yaw}"
        );
    }
}
