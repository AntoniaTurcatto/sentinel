use crate::rules::rule_errors::RuleError;
use crate::types::NumericWrapper;

pub mod rule_errors{
    #[derive(Debug, Clone)]
    pub enum RuleError {
        RequiredMissing,
        MaxLengthExceeded { max: usize, found: usize },
        MinLengthNotMet { min: usize, found: usize },
        ValueTooSmall { min: i32, found: i32 },
        ValueTooLarge { max: i32, found: i32 },
    }
}

pub enum Rule{
    Required,
    MaxLength(usize),
    MinLength(usize),
    MinValue(NumericWrapper),
    MaxValue(NumericWrapper),
}

pub struct RuleSet{
    rules: Vec<Rule>
}

pub trait Validator{
    fn validate(&self, rules: &RuleSet) -> Result<(), RuleError>;
}

impl RuleSet {
    pub fn new() -> Self{
        Self { rules: Vec::new() }
    }
    pub fn add_rule(&mut self, rule: Rule){
        self.rules.push(rule);
    }
}