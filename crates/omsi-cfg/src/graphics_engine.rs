//! Shared renderer preference, independent of a graphics device or backend.
//! The launcher, client and server can read the same configuration without
//! linking a graphics library. Runtime capability negotiation belongs to mX.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphicsEngine {
    Wgpu,
    #[default]
    Standard,
    Bindless,
    Auto,
    Legacy,
}

impl GraphicsEngine {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "wgpu" => Some(Self::Wgpu),
            "standard" => Some(Self::Standard),
            "bindless" => Some(Self::Bindless),
            "auto" => Some(Self::Auto),
            "legacy" => Some(Self::Standard),
            _ => None,
        }
    }

    pub fn from_saved(profile: &str, legacy_enabled: bool) -> Self {
        Self::parse(profile).unwrap_or(if legacy_enabled { Self::Standard } else { Self::Wgpu })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wgpu => "wgpu",
            Self::Standard => "standard",
            Self::Bindless => "bindless",
            Self::Auto => "auto",
            Self::Legacy => "legacy",
        }
    }

    pub fn uses_mx(self) -> bool {
        self != Self::Wgpu
    }
}

#[cfg(test)]
mod tests {
    use super::GraphicsEngine as E;

    #[test]
    fn preference_round_trips_and_overrides_legacy_toggle() {
        for engine in [E::Wgpu, E::Standard, E::Bindless, E::Auto] {
            assert_eq!(E::from_saved(engine.as_str(), false), engine);
            assert_eq!(E::from_saved(engine.as_str(), true), engine);
        }
        assert_eq!(E::default(), E::Standard);
        assert_eq!(E::from_saved("", true), E::Standard);
        assert_eq!(E::from_saved("legacy", true), E::Standard);
        assert_eq!(E::from_saved("", false), E::Wgpu);
        assert_eq!(E::from_saved("invalid", false), E::Wgpu);
        assert_eq!(E::from_saved(" AUTO ", false), E::Auto);
    }
}
