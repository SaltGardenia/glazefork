use std::str::FromStr;

use anyhow::bail;
use serde::{Deserialize, Serialize};
use wm_platform::Direction;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TilingDirection {
  Horizontal,
  Vertical,
}

impl TilingDirection {
  /// Gets the inverse of a given tiling direction.
  ///
  /// Example:
  /// ```
  /// # use wm_common::TilingDirection;
  /// let dir = TilingDirection::Horizontal.inverse();
  /// assert_eq!(dir, TilingDirection::Vertical);
  /// ```
  #[must_use]
  pub fn inverse(&self) -> Self {
    match self {
      Self::Horizontal => Self::Vertical,
      Self::Vertical => Self::Horizontal,
    }
  }

  /// Gets the tiling direction that is needed when moving or shifting
  /// focus in a given direction.
  ///
  /// Example:
  /// ```
  /// # use wm_common::TilingDirection;
  /// # use wm_platform::Direction;
  /// let dir = TilingDirection::from_direction(&Direction::Left);
  /// assert_eq!(dir, TilingDirection::Horizontal);
  /// ```
  #[must_use]
  pub fn from_direction(direction: &Direction) -> Self {
    match direction {
      Direction::Left | Direction::Right => Self::Horizontal,
      Direction::Up | Direction::Down => Self::Vertical,
    }
  }
}

impl FromStr for TilingDirection {
  type Err = anyhow::Error;

  /// Parses a string into a tiling direction.
  ///
  /// Example:
  /// ```
  /// # use wm_common::TilingDirection;
  /// # use std::str::FromStr;
  /// let dir = TilingDirection::from_str("horizontal");
  /// assert_eq!(dir.unwrap(), TilingDirection::Horizontal);
  ///
  /// let dir = TilingDirection::from_str("vertical");
  /// assert_eq!(dir.unwrap(), TilingDirection::Vertical);
  /// ```
  fn from_str(unparsed: &str) -> anyhow::Result<Self> {
    match unparsed {
      "horizontal" => Ok(Self::Horizontal),
      "vertical" => Ok(Self::Vertical),
      _ => bail!("Not a valid tiling direction: {unparsed}"),
    }
  }
}

#[cfg(test)]
mod tests {
  use wm_platform::Direction;

  use super::*;

  #[test]
  fn inverse_swaps_the_direction() {
    assert_eq!(
      TilingDirection::Horizontal.inverse(),
      TilingDirection::Vertical
    );
    assert_eq!(
      TilingDirection::Vertical.inverse(),
      TilingDirection::Horizontal
    );
  }

  #[test]
  fn from_direction_maps_horizontal_and_vertical_moves() {
    assert_eq!(
      TilingDirection::from_direction(&Direction::Left),
      TilingDirection::Horizontal
    );
    assert_eq!(
      TilingDirection::from_direction(&Direction::Right),
      TilingDirection::Horizontal
    );
    assert_eq!(
      TilingDirection::from_direction(&Direction::Up),
      TilingDirection::Vertical
    );
    assert_eq!(
      TilingDirection::from_direction(&Direction::Down),
      TilingDirection::Vertical
    );
  }

  #[test]
  fn from_str_accepts_known_names_and_rejects_others() {
    assert_eq!(
      "horizontal".parse::<TilingDirection>().unwrap(),
      TilingDirection::Horizontal
    );
    assert_eq!(
      "vertical".parse::<TilingDirection>().unwrap(),
      TilingDirection::Vertical
    );
    assert!("Horizontal".parse::<TilingDirection>().is_err());

    let err = "diagonal".parse::<TilingDirection>().unwrap_err();
    assert_eq!(err.to_string(), "Not a valid tiling direction: diagonal");
  }
}
