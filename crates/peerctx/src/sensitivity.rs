use std::fmt;
use std::str::FromStr;

use anyhow::{Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

/// How widely a piece of context may be shown. Ordered from least to most
/// sensitive: an engagement that discloses `Professional` sees `Public` and
/// `Professional` context, but never `Private`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Sensitivity {
    Public,
    Professional,
    Private,
}

impl FromStr for Sensitivity {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "public" => Ok(Self::Public),
            "professional" => Ok(Self::Professional),
            "private" => Ok(Self::Private),
            other => {
                bail!("unknown sensitivity `{other}` (expected public, professional or private)")
            }
        }
    }
}

impl fmt::Display for Sensitivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Public => "public",
            Self::Professional => "professional",
            Self::Private => "private",
        };
        f.write_str(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_from_public_to_private() {
        assert!(Sensitivity::Public < Sensitivity::Professional);
        assert!(Sensitivity::Professional < Sensitivity::Private);
    }

    #[test]
    fn parses_and_displays_round_trip() {
        for level in [
            Sensitivity::Public,
            Sensitivity::Professional,
            Sensitivity::Private,
        ] {
            assert_eq!(level.to_string().parse::<Sensitivity>().unwrap(), level);
        }
        assert!("secret".parse::<Sensitivity>().is_err());
    }
}
