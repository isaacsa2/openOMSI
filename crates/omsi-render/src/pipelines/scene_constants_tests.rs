use super::*;

/// Removing explicit GL defaults must resolve to the same WGSL specialization,
/// including cutout, sample coverage and painted terrain combinations.
#[test]
fn compact_gl_overrides_keep_shader_declared_values() {
    use wgpu::naga;
    let source = scene_shader_for(true, ArrayPath::Storage);
    let module = naga::front::wgsl::parse_str(&source).expect("GL scene source");
    for bits in 0..8 {
        let original = vec![
            ("ALPHA_TEST", (bits & 1) as f64),
            ("ALPHA_TO_COVERAGE", ((bits >> 1) & 1) as f64),
            ("TERRAIN_PAINT", ((bits >> 2) & 1) as f64),
        ];
        let mut compact = original.clone();
        compact_gl_constants(&mut compact);
        for (name, expected) in original {
            let value = compact
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, v)| *v);
            let actual = value.unwrap_or_else(|| {
                let variable = module
                    .overrides
                    .iter()
                    .find(|(_, variable)| variable.name.as_deref() == Some(name))
                    .unwrap()
                    .1;
                match module.global_expressions[variable.init.expect("WGSL default")] {
                    naga::Expression::Literal(naga::Literal::Bool(value)) => u8::from(value) as f64,
                    _ => panic!("expected a boolean shader default: {name}"),
                }
            });
            assert_eq!(actual, expected, "GL specialization {name}, case {bits}");
        }
    }
}

/// The A/B variants change only their requested compile-time constants.
#[test]
fn classic_shader_diagnostics_validate() {
    use wgpu::naga;
    let source = scene_shader_for(false, ArrayPath::Storage);
    let unchanged = specialize_classic_features(source.clone(), false, false);
    assert_eq!(unchanged, source);
    for (no_pbr, no_solar) in [(true, false), (false, true), (true, true)] {
        let variant = specialize_classic_features(source.clone(), no_pbr, no_solar);
        let pbr = format!("const CLASSIC_PBR_ENABLED: bool = {};", !no_pbr);
        let solar = format!("const CLASSIC_SOLAR_SAMPLING: bool = {};", !no_solar);
        assert!(variant.contains(&pbr));
        assert!(variant.contains(&solar));
        let module = naga::front::wgsl::parse_str(&variant).expect("classic A/B shader");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("classic A/B shader must validate");
    }
}
