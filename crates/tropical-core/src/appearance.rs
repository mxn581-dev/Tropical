use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Season {
    #[default]
    Auto,
    Christmas,
    NewYear,
    Default,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub season: Season,
    pub seasonal_effects: bool,
    pub reduced_motion: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            season: Season::Auto,
            seasonal_effects: true,
            reduced_motion: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edition {
    #[default]
    Lagoon,
    Christmas,
    NewYear {
        year: i32,
        countdown: bool,
    },
}

impl Season {
    pub fn today(self) -> Edition {
        self.on(Local::now().date_naive())
    }

    fn on(self, date: NaiveDate) -> Edition {
        let season = match (self, date.month(), date.day()) {
            (Self::Auto, 12, 15..=26) => Self::Christmas,
            (Self::Auto, 12, 27..) | (Self::Auto, 1, 1..=5) => Self::NewYear,
            _ => self,
        };
        match season {
            Self::Christmas => Edition::Christmas,
            Self::NewYear => {
                let countdown = date.month() == 12;
                Edition::NewYear {
                    year: date.year() + i32::from(countdown),
                    countdown,
                }
            }
            _ => Edition::Lagoon,
        }
    }
}

impl Edition {
    pub fn greeting(self) -> String {
        match self {
            Self::Lagoon => "Welcome. What shall we build?".into(),
            Self::Christmas => "Merry Christmas! Even Santa delegates.".into(),
            Self::NewYear {
                year,
                countdown: true,
            } => format!("Almost {year}. One last commit?"),
            Self::NewYear { .. } => "Happy New Year! New year, new commits.".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_calendar_edges_and_overrides() {
        for y in [1999, 2026, 2031] {
            let date = |m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
            let auto = |m, d| Season::Auto.on(date(m, d));
            assert_eq!(auto(12, 14), Edition::Lagoon);
            for day in 15..=26 {
                assert_eq!(auto(12, day), Edition::Christmas);
                assert_eq!(Season::Default.on(date(12, day)), Edition::Lagoon);
            }
            for day in 27..=31 {
                assert_eq!(
                    auto(12, day).greeting(),
                    format!("Almost {}. One last commit?", y + 1)
                );
            }
            for day in 1..=5 {
                let jan = Season::Auto.on(NaiveDate::from_ymd_opt(y + 1, 1, day).unwrap());
                assert_eq!(
                    jan,
                    Edition::NewYear {
                        year: y + 1,
                        countdown: false
                    }
                );
                assert_eq!(jan.greeting(), "Happy New Year! New year, new commits.");
            }
            assert_eq!(auto(1, 6), Edition::Lagoon);
            assert_eq!(auto(7, 1), Edition::Lagoon);
            assert_eq!(Season::Christmas.on(date(7, 1)), Edition::Christmas);
            assert_eq!(Season::NewYear.on(date(12, 15)), auto(12, 31));
        }
    }

    #[test]
    fn existing_and_partial_settings() {
        let legacy: Appearance = toml::from_str("").unwrap();
        assert_eq!(legacy, Appearance::default());
        let custom: Appearance =
            toml::from_str("season = 'new-year'\nreduced_motion = true").unwrap();
        assert_eq!(custom.season, Season::NewYear);
        assert!(custom.seasonal_effects && custom.reduced_motion);
        assert!(toml::from_str::<Appearance>("season = 'summer'").is_err());
    }
}
