//! Rule

use crate::peg::expression::Expression;

pub struct Rule {
  name: String,
  expression: Expression,
}

impl Rule {
  pub fn new(name: String, expression: Expression) -> Self {
    Self { name, expression }
  }

  pub fn name(&self) -> &String {
    &self.name
  }

  pub fn expression(&self) -> &Expression {
    &self.expression
  }
}
