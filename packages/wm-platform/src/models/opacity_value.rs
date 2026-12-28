use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OpacityValue(pub f32);

impl OpacityValue {
  #[must_use]
  pub fn to_alpha(&self) -> u8 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let alpha = (self.0 * 255.0).round() as u8;
    alpha
  }

  #[must_use]
  pub fn from_alpha(alpha: u8) -> Self {
    Self(f32::from(alpha) / 255.0)
  }
}

impl Default for OpacityValue {
  fn default() -> Self {
    Self(1.0)
  }
}

impl FromStr for OpacityValue {
  type Err = crate::ParseError;

  /// Parses a string for an opacity value. The string must be a percentage
  /// or a decimal number.
  ///
  /// Example:
  /// ```
  /// # use wm_platform::{OpacityValue};
  /// # use std::str::FromStr;
  /// let check = OpacityValue(0.75);
  /// let parsed = OpacityValue::from_str("75%");
  /// assert_eq!(parsed.unwrap(), check);
  /// ```
  fn from_str(unparsed: &str) -> Result<Self, crate::ParseError> {
    let unparsed = unparsed.trim();

    if unparsed.ends_with('%') {
      let percentage = unparsed
        .trim_end_matches('%')
        .parse::<f32>()
        .map_err(|_| crate::ParseError::Opacity(unparsed.to_string()))?;

      Ok(Self(percentage / 100.0))
    } else {
      unparsed
        .parse::<f32>()
        .map(Self)
        .map_err(|_| crate::ParseError::Opacity(unparsed.to_string()))
    }
  }
}

/// Deserialize an `OpacityValue` from either a number or a string.
impl<'de> Deserialize<'de> for OpacityValue {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "camelCase")]
    enum OpacityValueDe {
      Number(f32),
      String(String),
    }

    match OpacityValueDe::deserialize(deserializer)? {
      OpacityValueDe::Number(num) => Ok(Self(num)),
      OpacityValueDe::String(str) => {
        Self::from_str(&str).map_err(serde::de::Error::custom)
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_decimals_and_percentages() {
    assert_eq!(
      OpacityValue::from_str("0.75").unwrap(),
      OpacityValue(0.75)
    );
    assert_eq!(OpacityValue::from_str("75%").unwrap(), OpacityValue(0.75));
    assert_eq!(
      OpacityValue::from_str("  50%  ").unwrap(),
      OpacityValue(0.5)
    );
  }

  #[test]
  fn rejects_non_numeric_input() {
    for input in ["", "abc"] {
      assert!(
        matches!(
          OpacityValue::from_str(input),
          Err(crate::ParseError::Opacity(_))
        ),
        "{input}"
      );
    }
  }

  #[test]
  fn deserializes_from_number_and_string() {
    assert_eq!(
      serde_json::from_str::<OpacityValue>("0.4").unwrap(),
      OpacityValue(0.4)
    );
    assert_eq!(
      serde_json::from_str::<OpacityValue>("\"40%\"").unwrap(),
      OpacityValue(0.4)
    );
  }

  #[test]
  fn converts_between_alpha_and_fraction() {
    assert_eq!(OpacityValue(1.0).to_alpha(), 255);
    assert_eq!(OpacityValue(0.0).to_alpha(), 0);
    assert_eq!(OpacityValue(0.5).to_alpha(), 128);
    assert_eq!(OpacityValue::from_alpha(255), OpacityValue(1.0));
    assert_eq!(OpacityValue::from_alpha(0), OpacityValue(0.0));
  }
}
