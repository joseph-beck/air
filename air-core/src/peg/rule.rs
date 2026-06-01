//! Rule

use crate::peg::expression::Expression;

pub struct Rule {
  name: String,
  expression: Box<dyn Expression>,
}

impl Rule {
  pub fn new(name: String, expression: Box<dyn Expression>) -> Self {
    Self { name, expression }
  }

  pub fn name(&self) -> &String {
    &self.name
  }

  pub fn expression(&self) -> &Box<dyn Expression> {
    &self.expression
  }
}
