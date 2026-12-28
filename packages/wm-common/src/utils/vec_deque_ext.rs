use std::collections::VecDeque;

pub trait VecDequeExt<T>
where
  T: PartialEq,
{
  /// Shifts a value to a specified index in a `VecDeque`.
  ///
  /// Removes the value from its current position and inserts it at the
  /// target index, clamped to the deque length. Does nothing when the
  /// value is absent.
  fn shift_to_index(&mut self, target_index: usize, item: T);
}

impl<T> VecDequeExt<T> for VecDeque<T>
where
  T: PartialEq,
{
  fn shift_to_index(&mut self, target_index: usize, value: T) {
    if let Some(index) = self.iter().position(|e| e == &value) {
      self.remove(index);

      // Adjust for when the target index becomes out of bounds because of
      // the removal above.
      self.insert(target_index.clamp(0, self.len()), value);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn deque(values: &[i32]) -> VecDeque<i32> {
    values.iter().copied().collect()
  }

  #[test]
  fn moves_an_item_forward() {
    let mut values = deque(&[1, 2, 3, 4]);
    values.shift_to_index(3, 1);
    assert_eq!(values, deque(&[2, 3, 4, 1]));
  }

  #[test]
  fn moves_an_item_backward() {
    let mut values = deque(&[1, 2, 3, 4]);
    values.shift_to_index(0, 4);
    assert_eq!(values, deque(&[4, 1, 2, 3]));
  }

  #[test]
  fn clamps_an_out_of_bounds_target_index() {
    let mut values = deque(&[1, 2, 3]);
    values.shift_to_index(99, 1);
    assert_eq!(values, deque(&[2, 3, 1]));
  }

  #[test]
  fn leaves_the_deque_unchanged_when_the_item_is_absent() {
    let mut values = deque(&[1, 2, 3]);
    values.shift_to_index(0, 9);
    assert_eq!(values, deque(&[1, 2, 3]));
  }
}
