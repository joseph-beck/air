//! Expression

use std::fmt::{Display, Formatter, Result};

pub type Expressions = Vec<Expression>;

pub enum Expression {
  Any,
  Char(char),
  Literal(String),
  Choice(Expressions),
  Sequence(Expressions),
  Not(Box<Expression>),
  And(Box<Expression>),
  Optional(Box<Expression>),
  ZeroOrMore(Box<Expression>),
  OneOrMore(Box<Expression>),
  Named(String),
}

impl Expression {
  pub fn discriminant(&self) -> usize {
    match self {
      Expression::Any => 0,
      Expression::Char(_) => 1,
      Expression::Literal(_) => 2,
      Expression::Choice(_) => 3,
      Expression::Sequence(_) => 4,
      Expression::Not(_) => 5,
      Expression::And(_) => 6,
      Expression::Optional(_) => 7,
      Expression::ZeroOrMore(_) => 8,
      Expression::OneOrMore(_) => 9,
      Expression::Named(_) => 10,
    }
  }

  fn fmt_list(f: &mut Formatter<'_>, name: &str, items: &[Expression]) -> Result {
    write!(f, "{}(", name)?;
    for (i, expr) in items.iter().enumerate() {
      if i > 0 {
        write!(f, ", ")?;
      }
      write!(f, "{}", expr)?;
    }
    write!(f, ")")
  }
}

impl Display for Expression {
  fn fmt(&self, f: &mut Formatter<'_>) -> Result {
    match self {
      Expression::Any => write!(f, "Any"),
      Expression::Char(c) => write!(f, "Char({})", c),
      Expression::Literal(s) => write!(f, "Literal({})", s),
      Expression::Choice(exprs) => Self::fmt_list(f, "Choice", exprs),
      Expression::Sequence(exprs) => Self::fmt_list(f, "Sequence", exprs),
      Expression::Not(expr) => write!(f, "Not({})", expr),
      Expression::And(expr) => write!(f, "And({})", expr),
      Expression::Optional(expr) => write!(f, "Optional({})", expr),
      Expression::ZeroOrMore(expr) => write!(f, "ZeroOrMore({})", expr),
      Expression::OneOrMore(expr) => write!(f, "OneOrMore({})", expr),
      Expression::Named(name) => write!(f, "Named({})", name),
    }
  }
}
