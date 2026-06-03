//! Parser

use crate::{
  peg::{
    context::{Context, ContextBuilder},
    error::ParserError,
    expression::Expression,
    grammar::Grammar,
    history::History,
    packrat::Packrat,
  },
  tree::cst::Tree,
};

pub type ParserResult = Result<Tree, ParserError>;

pub struct ParserState {}

pub struct Parser {}

impl Parser {
  pub fn new() -> Self {
    Self {}
  }

  pub fn parse(&self, input: String, rule_name: String, grammar: Grammar) -> ParserResult {
    let rule = grammar
      .rule(&rule_name)
      .ok_or(ParserError::RuleNotFound(rule_name.to_string()))?;

    let history = History::default();

    let packrat = Packrat::default();

    let mut ctx = ContextBuilder::new(&grammar, &history, &packrat)
      .input(input)
      .position(0)
      .choice_depth(0)
      .current_rule(rule_name)
      .build();

    self.evaluate(rule.expression(), &mut ctx)
  }

  pub fn evaluate(&self, expression: &Expression, ctx: &mut Context) -> ParserResult {
    match expression {
      Expression::Any => self.any(ctx),
      Expression::Char(c) => self.char(*c, ctx),
      Expression::Literal(s) => self.literal(s, ctx),
      Expression::Choice(choices) => self.choice(choices, ctx),
      Expression::Sequence(seq) => self.sequence(seq, ctx),
      Expression::Not(expr) => self.not(expr, ctx),
      Expression::And(expr) => self.and(expr, ctx),
      Expression::Optional(expr) => self.optional(expr, ctx),
      Expression::ZeroOrMore(expr) => self.zero_or_more(expr, ctx),
      Expression::OneOrMore(expr) => self.one_or_more(expr, ctx),
      Expression::Named(name) => self.named(name, ctx),
    }
  }

  pub fn any(&self, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("any".to_string()))
  }

  pub fn char(&self, _c: char, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("char".to_string()))
  }

  pub fn literal(&self, _s: &String, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("literal".to_string()))
  }

  pub fn choice(&self, _choices: &Vec<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("choice".to_string()))
  }

  pub fn sequence(&self, _seq: &Vec<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("sequence".to_string()))
  }

  pub fn not(&self, _expr: &Box<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("not".to_string()))
  }

  pub fn and(&self, _expr: &Box<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("and".to_string()))
  }

  pub fn optional(&self, _expr: &Box<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("optional".to_string()))
  }

  pub fn zero_or_more(&self, _expr: &Box<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("zero_or_more".to_string()))
  }

  pub fn one_or_more(&self, _expr: &Box<Expression>, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("one_or_more".to_string()))
  }

  pub fn named(&self, _name: &String, _ctx: &mut Context) -> ParserResult {
    Ok(Tree::Leaf("named".to_string()))
  }
}

impl Default for Parser {
  fn default() -> Self {
    Self::new()
  }
}
