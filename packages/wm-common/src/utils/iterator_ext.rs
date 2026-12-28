use std::{collections::HashSet, hash::Hash};

/// Extension trait for iterators.
pub trait UniqueExt: Iterator {
  /// Returns an iterator that yields unique elements based on the key
  /// function.
  ///
  /// The key function must return a value that implements `Hash` and `Eq`.
  fn unique_by<K, F>(self, key_fn: F) -> UniqueBy<Self, K, F>
  where
    Self: Sized,
    K: Hash + Eq,
    F: FnMut(&Self::Item) -> K;
}

pub struct UniqueBy<I: Iterator, K, F> {
  iter: I,
  key_fn: F,
  seen: HashSet<K>,
}

// Implement the `Iterator` trait for the `UniqueBy` struct.
impl<I, K, F> Iterator for UniqueBy<I, K, F>
where
  I: Iterator,
  K: Hash + Eq,
  F: FnMut(&I::Item) -> K,
{
  type Item = I::Item;

  fn next(&mut self) -> Option<Self::Item> {
    for item in self.iter.by_ref() {
      let key = (self.key_fn)(&item);
      if self.seen.insert(key) {
        return Some(item);
      }
    }

    None
  }
}

// Implement the extension trait for all iterators.
impl<I: Iterator> UniqueExt for I {
  fn unique_by<K, F>(self, key_fn: F) -> UniqueBy<Self, K, F>
  where
    Self: Sized,
    K: Hash + Eq,
    F: FnMut(&Self::Item) -> K,
  {
    UniqueBy {
      iter: self,
      key_fn,
      seen: HashSet::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn unique_by_keeps_the_first_seen_item() {
    let items = [(1, "a"), (2, "b"), (1, "c"), (3, "d"), (2, "e")];
    let unique: Vec<_> =
      items.into_iter().unique_by(|(id, _)| *id).collect();
    assert_eq!(unique, vec![(1, "a"), (2, "b"), (3, "d")]);
  }

  #[test]
  fn unique_by_on_an_empty_iterator_yields_nothing() {
    let unique: Vec<i32> =
      std::iter::empty::<i32>().unique_by(|item| *item).collect();
    assert_eq!(unique, Vec::<i32>::new());
  }

  #[test]
  fn unique_by_deduplicates_by_a_derived_key() {
    let words = ["Alpha", "alpha", "Beta", "ALPHA", "beta"];
    let unique: Vec<_> = words
      .into_iter()
      .unique_by(|word| word.to_lowercase())
      .collect();
    assert_eq!(unique, vec!["Alpha", "Beta"]);
  }
}
