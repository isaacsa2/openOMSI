//! How bright a lamp's sprite is drawn in the plain pictures (Vanilla and Vanilla+).

/// The lamp's own brightness (0..2) under a sky as dark as `night` (0 day .. 1 night), as the
/// shader takes it: a factor on linear light.
///
/// Omsi.exe takes `((1 - ambient)^2 + 0.8) 0.6` of the lamp's brightness, one at most (0x5a01eb),
/// and multiplies the colour's bytes with it (0x59e0c5), as the screen shows them. Multiplied into
/// linear light as it stands, the 0.48 of a lamp by day came out as 0.72 on the screen: the
/// telltales of a dashboard glared in the sun. So by day the factor is converted, and the less the
/// darker it is: at night the lamps stay as they were.
pub(crate) fn plain_lamp_level(brightness: f32, night: f32) -> f32 {
    let night = night.clamp(0.0, 1.0);
    let shown = brightness * (night * night + 0.8) * 0.6;
    if !(shown > 0.0 && shown < 1.0) {
        return shown;
    }
    let linear = if shown <= 0.04045 {
        shown / 12.92
    } else {
        ((shown + 0.055) / 1.055).powf(2.4)
    };
    linear + (shown - linear) * night * night
}

#[cfg(test)]
mod tests {
    use super::plain_lamp_level;

    fn before(b: f32, night: f32) -> f32 {
        b * (night * night + 0.8) * 0.6
    }

    fn on_screen(linear: f32) -> f32 {
        if linear <= 0.0031308 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        }
    }

    /// By day the screen shows Omsi.exe's share of the lamp's colour.
    #[test]
    fn a_lamp_by_day_is_as_bright_as_in_omsi() {
        for (b, share) in [(0.25, 0.12), (0.5, 0.24), (1.0, 0.48), (2.0, 0.96)] {
            let shown = on_screen(plain_lamp_level(b, 0.0));
            assert!((shown - share).abs() < 1e-3, "lamp {b}: {shown}");
        }
    }

    #[test]
    fn a_lamp_at_night_stays_as_it_was() {
        for b in [0.1, 0.5, 0.9, 1.0, 1.5, 2.0] {
            assert!(
                (plain_lamp_level(b, 1.0) - before(b, 1.0)).abs() < 1e-6,
                "lamp {b}"
            );
        }
    }

    /// No lamp gets brighter than it was, a brighter one stays the brighter one, and the light
    /// grows with the dark without a jump.
    #[test]
    fn dusk_leads_from_one_to_the_other() {
        for n in 0..=100 {
            let night = n as f32 / 100.0;
            let mut last = 0.0;
            for i in 1..=40 {
                let b = i as f32 / 20.0;
                let level = plain_lamp_level(b, night);
                assert!(level <= before(b, night) + 1e-6, "lamp {b}, night {night}");
                assert!(level > last, "lamp {b}, night {night}");
                last = level;
                if n < 100 {
                    let next = plain_lamp_level(b, night + 0.01);
                    assert!(
                        (-1e-6..0.06).contains(&(next - level)),
                        "lamp {b}, night {night}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_dark_or_broken_lamp_passes_through() {
        assert_eq!(plain_lamp_level(0.0, 0.0), 0.0);
        assert!(plain_lamp_level(f32::NAN, 0.0).is_nan());
    }
}
