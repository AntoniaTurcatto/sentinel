pub mod types;
pub mod rules;

use crate::rules::{RuleSet, Validator};
use crate::rules::rule_errors::RuleError;

pub struct Fact<T>{
    value: T,
}

impl<T> Fact<T>{
    pub fn new(value: T) -> Self{
        Self{ value }
    }
}

impl<T> Validator for Fact<T>{
    fn validate(&self, rules: &RuleSet) -> Result<(), RuleError> {
        unimplemented!();
    }
}

/*
pub fn validate_values(values: &Vec<Value>) -> Result<(), Vec<RuleError>>{
    let mut errors: Vec<RuleError> = Vec::new();

    for value in values {
        if let Err(e) = value.validate(){
            errors.push(e);
        }
    }

    match errors.len(){
        0 => Ok(()),
        _ => Err(errors),
    }
}
*/