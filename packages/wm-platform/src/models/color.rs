use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Color {
  pub r: u8,
  pub g: u8,
  pub b: u8,
  pub a: u8,
}

impl Color {
  #[must_use]
  #[allow(clippy::missing_panics_doc)]
  pub fn to_bgr(&self) -> u32 {
    let bgr = format!("{:02x}{:02x}{:02x}", self.b, self.g, self.r);
    // SAFETY: An invalid hex value is unrepresentable.
    u32::from_str_radix(&bgr, 16).unwrap()
  }
}

impl FromStr for Color {
  type Err = crate::ParseError;

  fn from_str(unparsed: &str) -> Result<Self, crate::ParseError> {
    let invalid = || crate::ParseError::Color(unparsed.to_string());

    let hex = unparsed.strip_prefix('#').ok_or_else(invalid)?;

    // Validate the byte length and ASCII-ness before slicing so that
    // short or multi-byte input returns an error instead of panicking.
    if !matches!(hex.len(), 6 | 8) || !hex.is_ascii() {
      return Err(invalid());
    }

    let parse_hex = |slice: &str| -> Result<u8, crate::ParseError> {
      u8::from_str_radix(slice, 16).map_err(|_| invalid())
    };

    let r = parse_hex(&hex[0..2])?;
    let g = parse_hex(&hex[2..4])?;
    let b = parse_hex(&hex[4..6])?;

    let a = if hex.len() == 8 {
      parse_hex(&hex[6..8])?
    } else {
      255
    };

    Ok(Self { r, g, b, a })
  }
}

/// Deserialize a `Color` from either a string or a struct.
impl<'de> Deserialize<'de> for Color {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ColorDe {
      Struct { r: u8, g: u8, b: u8, a: u8 },
      String(String),
    }

    match ColorDe::deserialize(deserializer)? {
      ColorDe::Struct { r, g, b, a } => Ok(Self { r, g, b, a }),
      ColorDe::String(str) => {
        Self::from_str(&str).map_err(serde::de::Error::custom)
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use std::str::FromStr;

  use super::Color;

  fn channels(color: &Color) -> (u8, u8, u8, u8) {
    (color.r, color.g, color.b, color.a)
  }

  #[test]
  fn parses_six_digit_hex() {
    let color = Color::from_str("#FF8000").unwrap();
    assert_eq!(channels(&color), (255, 128, 0, 255));
    assert_eq!(color.to_bgr(), 0x0000_80ff);
  }

  #[test]
  fn parses_eight_digit_hex_with_alpha() {
    let color = Color::from_str("#11223344").unwrap();
    assert_eq!(channels(&color), (0x11, 0x22, 0x33, 0x44));
    assert_eq!(color.to_bgr(), 0x0033_2211);
  }

  #[test]
  fn parses_lowercase_hex() {
    let color = Color::from_str("#a1b2c3").unwrap();
    assert_eq!(channels(&color), (0xa1, 0xb2, 0xc3, 0xff));
  }

  #[test]
  fn deserializes_from_hex_string_and_struct() {
    let from_string: Color =
      serde_json::from_str(r##""#102030""##).unwrap();
    assert_eq!(channels(&from_string), (0x10, 0x20, 0x30, 0xff));

    let from_struct: Color =
      serde_json::from_str(r#"{"r": 1, "g": 2, "b": 3, "a": 4}"#).unwrap();
    assert_eq!(channels(&from_struct), (1, 2, 3, 4));
  }

  #[test]
  fn rejects_malformed_hex_without_panicking() {
    let malformed = [
      "",
      "#",
      "#fff",
      "#fff0",
      "#12345",
      "#1234567",
      "#123456789",
      "123456",
      "#12345g",
      "#g12345",
      "#é1234",
      "#é12345",
    ];
    for input in malformed {
      assert!(
        Color::from_str(input).is_err(),
        "{input:?} should be rejected"
      );
    }
  }

  #[test]
  fn reports_the_invalid_color_in_the_error() {
    match Color::from_str("#fff") {
      Err(crate::ParseError::Color(value)) => {
        assert_eq!(value, "#fff");
      }
      other => panic!("unexpected result: {other:?}"),
    }
  }

  #[test]
  fn deserializing_malformed_hex_returns_an_error() {
    let result: Result<Color, _> = serde_json::from_str(r##""#fff""##);
    assert!(result.is_err());
  }
}
