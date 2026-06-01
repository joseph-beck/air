//! Grammar

use std::collections::HashMap;

use crate::peg::rule::Rule;

pub struct Grammar {
  rules: HashMap<String, Rule>,
}

impl Grammar {
  pub fn new(rules: Vec<Rule>) -> Self {
    let rules_map = rules.into_iter().map(|rule| (rule.name().clone(), rule)).collect();

    Self { rules: rules_map }
  }

  pub fn rules(&self) -> &HashMap<String, Rule> {
    &self.rules
  }

  pub fn rule(&self, name: &String) -> Option<&Rule> {
    self.rules.get(name)
  }
}

impl Default for Grammar {
  fn default() -> Self {
    Self { rules: HashMap::new() }
  }
}
