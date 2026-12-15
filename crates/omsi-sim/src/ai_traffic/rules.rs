//! Which of openOMSI's own rules the AI traffic keeps on top of OMSI 2's (see
//! `docs/AI_RULES.md`). In OMSI 2's base (`AiRules::OMSI`, the game's default) every rule
//! Omsi.exe does not have is off; a rule switched on brings back openOMSI's behaviour for
//! that part alone. A simulation is made with all of them (`AiRules::OPENOMSI`), as the
//! traffic was before, and the game sets what its settings ask.

/// openOMSI's rules on top of OMSI 2's base, each on (`true`) or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiRules {
    /// A road vehicle's body is a free bicycle model steered by pure pursuit, which the
    /// planner follows (`ai_motion::AiBody::drive`, `body_link`). Off: it moves on its way
    /// as OMSI 2 moves it along its path (`AiBody::track`) and never cuts a corner over the
    /// kerb.
    pub free_body: bool,
    /// A vehicle looks along its way for the map's collision boxes and meshes and stops
    /// short of them, or nudges round them (`scenery`). OMSI 2's AI keeps to its paths and
    /// knows nothing of the scenery.
    pub keep_out_of_scenery: bool,
}

impl AiRules {
    /// OMSI 2's base: none of openOMSI's own rules.
    pub const OMSI: AiRules = AiRules {
        free_body: false,
        keep_out_of_scenery: false,
    };
    /// Every rule openOMSI has: the traffic as it was before the OMSI base.
    pub const OPENOMSI: AiRules = AiRules {
        free_body: true,
        keep_out_of_scenery: true,
    };
}

/// The rules by their names in the settings (`ai_rules`), in the order they are written.
const NAMES: [&str; 2] = ["free_body", "scenery"];

impl AiRules {
    fn slot(&mut self, k: usize) -> &mut bool {
        match k {
            0 => &mut self.free_body,
            _ => &mut self.keep_out_of_scenery,
        }
    }

    /// The setting `ai_rules`: the names of the rules switched on, separated by commas;
    /// empty for OMSI 2's base, `all` for every one. Names it does not know are left out.
    pub fn parse(text: &str) -> AiRules {
        let mut r = AiRules::OMSI;
        for name in text.split(',').map(|n| n.trim().to_ascii_lowercase()) {
            if name == "all" {
                r = AiRules::OPENOMSI;
            } else if let Some(k) = NAMES.iter().position(|n| *n == name) {
                *r.slot(k) = true;
            }
        }
        r
    }

    /// The setting's text for these rules (`parse` reads it back).
    pub fn text(mut self) -> String {
        if self == AiRules::OPENOMSI {
            return "all".into();
        }
        (0..NAMES.len())
            .filter(|&k| *self.slot(k))
            .map(|k| NAMES[k])
            .collect::<Vec<_>>()
            .join(",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_names_the_rules_switched_on() {
        assert_eq!(AiRules::parse(""), AiRules::OMSI);
        assert_eq!(AiRules::parse("all"), AiRules::OPENOMSI);
        let one = AiRules::parse(" Scenery ,nonsense");
        assert!(one.keep_out_of_scenery && !one.free_body);
        for r in [AiRules::OMSI, AiRules::OPENOMSI, one] {
            assert_eq!(AiRules::parse(&r.text()), r);
        }
        assert_eq!(AiRules::parse("free_body,scenery").text(), "all");
    }
}
