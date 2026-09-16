use crate::error::AltstoreError;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::{
    fmt::{Debug, Display, Formatter},
    str::FromStr,
};

#[derive(Copy, Clone, Eq, PartialEq)]
#[repr(transparent)]
pub struct Color(pub u32);

impl FromStr for Color {
    type Err = AltstoreError;

    fn from_str(hex_string: &str) -> Result<Self, Self::Err> {
        let prefixless = hex_string.strip_prefix('#').unwrap_or(hex_string);

        // altstore impl supports alpha channel
        // https://github.com/altstoreio/AltStore/blob/56854e66fef2eac32dad88dcbad1dc131d430e60/AltStoreCore/Extensions/UIColor%2BHex.swift#L32
        if !matches!(prefixless.len(), 3 | 6 | 8) {
            return Err(AltstoreError::InvalidHexColor(hex_string.to_string()));
        }

        if let Ok(value) = u32::from_str_radix(prefixless, 16) {
            Ok(Self(value))
        } else {
            Err(AltstoreError::InvalidHexColor(hex_string.to_string()))
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "#")?;
        }

        let width = match self.0 {
            0..=0xFF => 3,
            0x100..=0xFFF_FFF => 6,
            _ => 8,
        };

        write!(f, "{:0width$x}", self.0)
    }
}

impl Debug for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#x}", self.0)
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct Visitor;

        impl de::Visitor<'_> for Visitor {
            type Value = Color;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                write!(
                    formatter,
                    "hexadecimal string with optionally prepended # sign"
                )
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                eprintln!("serde got {v:?}");
                Color::from_str(v).map_err(|err| de::Error::custom(err.to_string()))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

impl Serialize for Color {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{self:#}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Color;
    use serde_json::from_str;
    use std::collections::HashMap;

    #[test]
    fn str_parse() {
        assert!("FAF".parse::<Color>().is_ok());
        assert!("F74703".parse::<Color>().is_ok());
        assert!("#F74703".parse::<Color>().is_ok());

        assert!("F7470".parse::<Color>().is_err());
        assert!("H74703".parse::<Color>().is_err());
        assert!("#H74703".parse::<Color>().is_err());
    }

    #[test]
    fn serde_parse_invalid() {
        let json = "{\"color\": \"ffcabade0\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_err());

        let json = "{\"color\": \"#ff\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_err());

        let json = "{\"color\": \"i am the color\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_err());

        let json = "{\"color\": 0x123456}";
        assert!(from_str::<HashMap<String, Color>>(json).is_err());
    }

    #[test]
    fn serde_parse_valid() {
        let json = "{\"color\": \"123456\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_ok());

        let json = "{\"color\": \"000\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_ok());

        let json = "{\"color\": \"#123456\"}";
        assert!(from_str::<HashMap<String, Color>>(json).is_ok());
    }

    #[test]
    fn test_formatting() {
        assert_eq!(Color(0).to_string(), "000");
        assert_eq!(Color(1).to_string(), "001");
        assert_eq!(Color(0x0a1).to_string(), "0a1");
        assert_eq!(Color(0x0a0b1c).to_string(), "0a0b1c");
        assert_eq!(Color(0x0a0b1cff).to_string(), "0a0b1cff");
    }
}
