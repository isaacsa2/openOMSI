use glam::{DVec3, Vec3};
use omsi_render::{Camera, Corona, Lighting, RenderOptions, Renderer};
use omsi_texture::Image;

#[test]
#[ignore = "requires a graphics adapter; run with --ignored on a GPU host"]
fn compact_vehicle_coronas_preserve_off_center_bitmap_details() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut renderer = pollster::block_on(Renderer::new_with(
        &instance,
        None,
        Some(wgpu::TextureFormat::Rgba8UnormSrgb),
        RenderOptions {
            light_glow: true,
            msaa: 1,
            ssao: false,
            fxaa: false,
            render_scale: 1.0,
            ..Default::default()
        },
    ))
    .expect("test renderer");
    let mut rgba = vec![0; 32 * 16 * 4];
    for y in 5..11 {
        for x in [7..11, 21..25].into_iter().flatten() {
            let i = (y * 32 + x) * 4;
            rgba[i..i + 4].copy_from_slice(&[255, 220, 100, 255]);
        }
    }
    renderer.set_corona_texture(
        7,
        &Image {
            width: 32,
            height: 16,
            rgba,
            has_alpha: false,
        },
    );
    let mut scene = renderer.new_scene();
    let camera = Camera {
        position: DVec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_deg: 90.0,
        near: 0.1,
        far: 100.0,
    };
    let night = Lighting {
        enhanced: true,
        shadows: false,
        sun_dir: -Vec3::Z,
        sun_intensity: 0.0,
        fog_density: 0.0,
        night: 1.0,
        ..Default::default()
    };
    let baseline = renderer
        .render_to_image(&mut scene, 96, 96, &camera, &night)
        .unwrap();
    scene.coronas = vec![Corona {
        position: DVec3::new(0.0, 3.0, 0.0),
        size: 1.5,
        color: [1.0; 3],
        brightness: 2.0,
        vehicle_lamp: true,
        texture: 7,
        ..Default::default()
    }];
    let image = renderer
        .render_to_image(&mut scene, 96, 96, &camera, &night)
        .unwrap();
    let lit_pixels: Vec<_> = image
        .chunks_exact(4)
        .enumerate()
        .filter_map(|(i, px)| {
            let x = i % 96;
            let y = i / 96;
            let delta = px[0].saturating_sub(baseline[i * 4]);
            (delta > 20 && (30..66).contains(&y)).then_some((x, y, delta))
        })
        .collect();
    let count = |x_range: std::ops::Range<usize>| {
        lit_pixels
            .iter()
            .filter(|(x, y, _)| x_range.contains(x) && (32..64).contains(y))
            .count()
    };
    let left = count(30..44);
    let center = count(44..52);
    let right = count(52..66);
    assert!(left > 20, "left LED detail was lost or shifted");
    assert!(right > 20, "right LED detail was lost or shifted");
    assert!(
        center * 2 < left.min(right),
        "LED bitmap collapsed toward the center"
    );
}

#[test]
#[ignore = "requires a graphics adapter; run with --ignored on a GPU host"]
fn compact_vehicle_coronas_only_change_the_picture_with_glow_enabled() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let camera = Camera {
        position: DVec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_deg: 90.0,
        near: 0.1,
        far: 100.0,
    };
    let night = Lighting {
        enhanced: true,
        shadows: false,
        sun_dir: -Vec3::Z,
        sun_intensity: 0.0,
        fog_density: 0.0,
        night: 1.0,
        ..Default::default()
    };

    for glow in [false, true] {
        let mut renderer = pollster::block_on(Renderer::new_with(
            &instance,
            None,
            Some(wgpu::TextureFormat::Rgba8UnormSrgb),
            RenderOptions {
                light_glow: glow,
                msaa: 1,
                ssao: false,
                fxaa: false,
                render_scale: 1.0,
                ..Default::default()
            },
        ))
        .expect("test renderer");
        let mut picture = |vehicle_lamp| {
            let mut scene = renderer.new_scene();
            scene.coronas = vec![Corona {
                position: DVec3::new(0.0, 10.0, 0.0),
                size: 1.0,
                color: [1.0; 3],
                brightness: 2.0,
                vehicle_lamp,
                ..Default::default()
            }];
            renderer
                .render_to_image(&mut scene, 64, 64, &camera, &night)
                .unwrap()
        };
        let original = picture(false);
        let vehicle = picture(true);
        assert_eq!(original == vehicle, !glow, "Glow of lights: {glow}");
    }
}

#[test]
#[ignore = "requires a graphics adapter; run with --ignored on a GPU host"]
fn a_lamp_with_equal_cones_shows_from_the_side() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut renderer = pollster::block_on(Renderer::new_with(
        &instance,
        None,
        Some(wgpu::TextureFormat::Rgba8UnormSrgb),
        RenderOptions {
            msaa: 1,
            ssao: false,
            fxaa: false,
            render_scale: 1.0,
            ..Default::default()
        },
    ))
    .expect("test renderer");
    let camera = Camera {
        position: DVec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_deg: 90.0,
        near: 0.1,
        far: 100.0,
    };
    let half_cone = |deg: f32| (deg * 0.5).to_radians().cos();
    for enhanced in [false, true] {
        let light = Lighting {
            enhanced,
            shadows: false,
            sun_dir: -Vec3::Z,
            sun_intensity: 0.0,
            fog_density: 0.0,
            night: 1.0,
            ..Default::default()
        };
        // the lamp faces 60 degrees away from the eye
        let mut picture = |inner: f32, outer: f32, brightness: f32| {
            let mut scene = renderer.new_scene();
            scene.coronas = vec![Corona {
                position: DVec3::new(0.0, 3.0, 0.0),
                size: 1.0,
                color: [1.0, 0.6, 0.0],
                brightness,
                direction: Vec3::new(60f32.to_radians().sin(), -60f32.to_radians().cos(), 0.0),
                inner_cos: half_cone(inner),
                cone_cos: half_cone(outer),
                ..Default::default()
            }];
            renderer
                .render_to_image(&mut scene, 64, 64, &camera, &light)
                .unwrap()
        };
        let half = picture(170.0, 175.0, 0.5);
        assert_eq!(picture(30.0, 30.0, 1.0), half, "enhanced: {enhanced}");
        assert_ne!(picture(30.0, 30.0, 0.0), half, "enhanced: {enhanced}");
    }
}

/// Vanilla: a lamp by day is as bright as Omsi.exe draws it, at night as it was; a star keeps
/// its size; Enhanced has its own light.
#[test]
#[ignore = "requires a graphics adapter; run with --ignored on a GPU host"]
fn a_lamp_by_day_is_not_brighter_than_in_omsi() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut renderer = pollster::block_on(Renderer::new_with(
        &instance,
        None,
        Some(wgpu::TextureFormat::Rgba8UnormSrgb),
        RenderOptions {
            msaa: 1,
            ssao: false,
            fxaa: false,
            render_scale: 1.0,
            ..Default::default()
        },
    ))
    .expect("test renderer");
    renderer.set_corona_texture(
        7,
        &Image {
            width: 8,
            height: 8,
            rgba: vec![255; 8 * 8 * 4],
            has_alpha: false,
        },
    );
    let camera = Camera {
        position: DVec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_deg: 90.0,
        near: 0.1,
        far: 100.0,
    };
    let mut picture = |night: f32, enhanced: bool, brightness: f32, size: f32, flags: u8| {
        let light = Lighting {
            enhanced,
            shadows: false,
            sun_dir: -Vec3::Z,
            sun_intensity: 0.0,
            fog_density: 0.0,
            night,
            sky_color: Vec3::ZERO,
            fog_color: Vec3::ZERO,
            ambient: Vec3::ZERO,
            ..Default::default()
        };
        let mut scene = renderer.new_scene();
        scene.coronas = vec![Corona {
            position: DVec3::new(0.0, 3.0, 0.0),
            size,
            color: [1.0, 0.0, 0.0],
            brightness,
            flags,
            texture: 7,
            ..Default::default()
        }];
        let image = renderer
            .render_to_image(&mut scene, 64, 64, &camera, &light)
            .unwrap();
        let lit = image.chunks_exact(4).filter(|px| px[0] > 8).count();
        (image[(32 * 64 + 32) * 4] as i32, lit)
    };
    for (night, brightness, red) in [
        (0.0, 0.5, 61),
        (0.0, 1.0, 122),
        (0.0, 2.0, 245),
        // (as before)
        (1.0, 0.5, 194),
        (1.0, 1.0, 255),
        (1.0, 2.0, 255),
    ] {
        let drawn = picture(night, false, brightness, 1.5, 0).0;
        println!("night {night}, lamp {brightness}: {drawn}");
        assert!((drawn - red).abs() <= 2, "{night} {brightness}: {drawn}");
    }
    // a star's size goes with OMSI's strength, 0.48 by day, whatever its light is drawn with
    let star = picture(0.0, false, 1.0, 1.5, 8);
    assert_eq!(star, picture(0.0, false, 1.0, 1.5 * 0.48, 0));
    println!("Enhanced by day: {:?}", picture(0.0, true, 1.0, 1.5, 0));
}
