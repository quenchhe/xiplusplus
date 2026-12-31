use crate::span::Span;
use crate::value::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct RuntimeError {
    pub span: Span,
    pub message: String,
}

#[derive(Debug)]
pub struct Environment {
    pub variables: RefCell<HashMap<String, Value>>,
    pub parent: Option<Rc<Environment>>,
}

impl Environment {
    pub fn new(parent: Option<Rc<Environment>>) -> Rc<Self> {
        Rc::new(Self {
            variables: RefCell::new(HashMap::new()),
            parent,
        })
    }

    pub fn declare(&self, name: &str, value: Value, span: Span) -> Result<(), RuntimeError> {
        let mut variables = self.variables.borrow_mut();
        if variables.contains_key(name) {
            return Err(RuntimeError {
                span,
                message: format!("variable '{name}' already declared"),
            });
        }
        variables.insert(name.to_string(), value);
        Ok(())
    }

    pub fn get(self: &Rc<Self>, name: &str, span: Span) -> Result<Value, RuntimeError> {
        if let Some(value) = self.variables.borrow().get(name) {
            return Ok(value.clone());
        }
        if let Some(parent) = &self.parent {
            return parent.get(name, span);
        }
        Err(RuntimeError {
            span,
            message: format!("undeclared variable '{name}'"),
        })
    }

    pub fn assign(
        self: &Rc<Self>,
        name: &str,
        value: Value,
        span: Span,
    ) -> Result<(), RuntimeError> {
        if self.variables.borrow().contains_key(name) {
            self.variables.borrow_mut().insert(name.to_string(), value);
            return Ok(());
        }
        if let Some(parent) = &self.parent {
            return parent.assign(name, value, span);
        }
        Err(RuntimeError {
            span,
            message: format!("undeclared variable '{name}'"),
        })
    }
}
