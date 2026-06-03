use std::collections::HashMap;

use crate::peg::parser::ParserResult;

pub type PackratKey = (String, usize);

pub type PackratEntry = ParserResult;

pub struct Packrat {
  memo: HashMap<PackratKey, PackratEntry>,
}

impl Packrat {
  pub fn new() -> Self {
    Self { memo: HashMap::new() }
  }

  pub fn get(&self, key: &PackratKey) -> Option<&PackratEntry> {
    self.memo.get(key)
  }

  pub fn insert(&mut self, key: PackratKey, entry: PackratEntry) {
    self.memo.insert(key, entry);
  }
}

impl Default for Packrat {
  fn default() -> Self {
    Self::new()
  }
}
