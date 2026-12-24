use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Requested reasoning budget. Models may clamp or decline a level.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    #[default]
    Default,
    Low,
    Medium,
    High,
    XHigh,
    Max,
}

impl Effort {
    pub const LEVELS: [Self; 6] = [
        Self::Default,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::XHigh,
        Self::Max,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }
}

impl fmt::Display for Effort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl FromStr for Effort {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.eq_ignore_ascii_case("reset") {
            return Ok(Self::Default);
        }
        Self::LEVELS
            .into_iter()
            .find(|level| level.key().eq_ignore_ascii_case(input))
            .ok_or("expected default, low, medium, high, xhigh or max")
    }
}

#[test]
fn only_named_levels_round_trip() {
    for level in Effort::LEVELS {
        assert_eq!(level.to_string().parse(), Ok(level));
        assert_eq!(serde_json::to_value(level).unwrap(), level.key());
    }
    assert_eq!("reset".parse(), Ok(Effort::Default));
    assert!("high --yolo".parse::<Effort>().is_err());
}
