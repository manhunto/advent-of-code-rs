use clap::ValueEnum;
use std::fmt::{Display, Formatter};

#[derive(Clone, Debug, Eq, PartialEq, Copy, Ord, PartialOrd, ValueEnum)]
pub enum Year {
    #[value(name = "2015")]
    Year2015 = 2015,
    #[value(name = "2016")]
    Year2016 = 2016,
    #[value(name = "2023")]
    Year2023 = 2023,
    #[value(name = "2024")]
    Year2024 = 2024,
    #[value(name = "2025")]
    Year2025 = 2025,
    #[value(name = "2026")]
    Year2026 = 2026,
}

impl TryFrom<i32> for Year {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::from_str(&value.to_string(), false).map_err(|_| {
            format!("Year {value} is not supported yet. Add it with /new-year {value}")
        })
    }
}

impl Display for Year {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", *self as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_display_and_parse() {
        assert_eq!("2024", Year::Year2024.to_string());
        assert_eq!(Ok(Year::Year2016), Year::from_str("2016", false));
        assert!(Year::from_str("2017", false).is_err());
    }

    #[test]
    fn year_from_number() {
        assert_eq!(Ok(Year::Year2025), Year::try_from(2025));
        assert!(Year::try_from(2017).is_err());
    }

    #[test]
    fn years_are_ordered() {
        assert!(Year::Year2015 < Year::Year2025);
        assert!(Year::Year2024 > Year::Year2023);
    }
}
