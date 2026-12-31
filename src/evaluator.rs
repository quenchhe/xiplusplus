use crate::ast::{BinaryOp, Expr, Statement, UnaryOp};
use crate::environment::{Environment, RuntimeError};
use crate::span::Span;
use crate::value::{type_name, value_string, FunctionValue, Value};
use std::rc::Rc;

enum Flow {
    Next,
    Return(Value),
}

pub fn evaluate(statements: &[Statement]) -> Result<Vec<String>, RuntimeError> {
    let global = Environment::new(None);
    let mut output = Vec::new();
    for statement in statements {
        let flow = eval_statement(statement, &global, &mut output, 0)?;
        if matches!(flow, Flow::Return(_)) {
            return Ok(output);
        }
    }
    Ok(output)
}

fn eval_statement(
    statement: &Statement,
    environment: &Rc<Environment>,
    output: &mut Vec<String>,
    call_depth: usize,
) -> Result<Flow, RuntimeError> {
    match statement {
        Statement::Let { name, expr } => {
            let value = eval_expr(expr, environment, output, call_depth)?;
            environment.declare(name, value, expr_span(expr))?;
            Ok(Flow::Next)
        }
        Statement::Assign { name, expr } => {
            let value = eval_expr(expr, environment, output, call_depth)?;
            let span = expr_span(expr);
            environment.assign(name, value, span)?;
            Ok(Flow::Next)
        }
        Statement::Function { name, params, body } => {
            let placeholder = Rc::new(FunctionValue {
                name: name.clone(),
                params: params.clone(),
                body: body.clone(),
                closure: environment.clone(),
            });
            environment.declare(name, Value::Function(placeholder), expr_span_placeholder())?;
            Ok(Flow::Next)
        }
        Statement::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let condition_value = eval_expr(condition, environment, output, call_depth)?;
            let chosen = if let Value::Bool(value) = condition_value {
                value
            } else {
                return Err(RuntimeError {
                    span: expr_span(condition),
                    message: format!(
                        "if condition must be bool, got {}",
                        type_name(&condition_value)
                    ),
                });
            };
            if chosen {
                let scope = Environment::new(Some(environment.clone()));
                eval_block(then_branch, &scope, output, call_depth)
            } else if let Some(branch) = else_branch {
                let scope = Environment::new(Some(environment.clone()));
                eval_block(branch, &scope, output, call_depth)
            } else {
                Ok(Flow::Next)
            }
        }
        Statement::While { condition, body } => loop {
            let condition_value = eval_expr(condition, environment, output, call_depth)?;
            let chosen = if let Value::Bool(value) = condition_value {
                value
            } else {
                return Err(RuntimeError {
                    span: expr_span(condition),
                    message: format!(
                        "while condition must be bool, got {}",
                        type_name(&condition_value)
                    ),
                });
            };
            if !chosen {
                break Ok(Flow::Next);
            }
            let scope = Environment::new(Some(environment.clone()));
            match eval_block(body, &scope, output, call_depth)? {
                Flow::Next => {}
                flow @ Flow::Return(_) => break Ok(flow),
            }
        },
        Statement::Return(expr) => {
            let value = match expr {
                Some(expr) => eval_expr(expr, environment, output, call_depth)?,
                None => Value::Nil,
            };
            Ok(Flow::Return(value))
        }
        Statement::Block(statements) => {
            let scope = Environment::new(Some(environment.clone()));
            eval_block(statements, &scope, output, call_depth)
        }
        Statement::Expr(expr) => {
            eval_expr(expr, environment, output, call_depth)?;
            Ok(Flow::Next)
        }
    }
}

fn eval_block(
    statements: &[Statement],
    environment: &Rc<Environment>,
    output: &mut Vec<String>,
    call_depth: usize,
) -> Result<Flow, RuntimeError> {
    for statement in statements {
        let flow = eval_statement(statement, environment, output, call_depth)?;
        if matches!(flow, Flow::Return(_)) {
            return Ok(flow);
        }
    }
    Ok(Flow::Next)
}

fn eval_expr(
    expr: &Expr,
    environment: &Rc<Environment>,
    output: &mut Vec<String>,
    call_depth: usize,
) -> Result<Value, RuntimeError> {
    match expr {
        Expr::Int(value) => Ok(Value::Int(*value)),
        Expr::Float(value) => Ok(Value::Float(*value)),
        Expr::String(value) => Ok(Value::String(value.clone())),
        Expr::Bool(value) => Ok(Value::Bool(*value)),
        Expr::Nil => Ok(Value::Nil),
        Expr::Identifier(name) => environment.get(name, expr_span(expr)),
        Expr::Unary { op, expr, span } => {
            let value = eval_expr(expr, environment, output, call_depth)?;
            match op {
                UnaryOp::Not => match value {
                    Value::Bool(value) => Ok(Value::Bool(!value)),
                    value => Err(RuntimeError {
                        span: *span,
                        message: format!("cannot apply ! to {}", type_name(&value)),
                    }),
                },
                UnaryOp::Negate => match value {
                    Value::Int(value) => {
                        value
                            .checked_neg()
                            .map(Value::Int)
                            .ok_or_else(|| RuntimeError {
                                span: *span,
                                message: "integer overflow".to_string(),
                            })
                    }
                    Value::Float(value) => Ok(Value::Float(-value)),
                    value => Err(RuntimeError {
                        span: *span,
                        message: format!("cannot negate {}", type_name(&value)),
                    }),
                },
            }
        }
        Expr::Binary {
            left,
            op,
            right,
            span,
        } => {
            if *op == BinaryOp::And {
                let left_value = eval_expr(left, environment, output, call_depth)?;
                let left_bool = require_bool(left_value, *span, "&&")?;
                if !left_bool {
                    return Ok(Value::Bool(false));
                }
                let right_value = eval_expr(right, environment, output, call_depth)?;
                let right_bool = require_bool(right_value, *span, "&&")?;
                return Ok(Value::Bool(right_bool));
            }
            if *op == BinaryOp::Or {
                let left_value = eval_expr(left, environment, output, call_depth)?;
                let left_bool = require_bool(left_value, *span, "||")?;
                if left_bool {
                    return Ok(Value::Bool(true));
                }
                let right_value = eval_expr(right, environment, output, call_depth)?;
                let right_bool = require_bool(right_value, *span, "||")?;
                return Ok(Value::Bool(right_bool));
            }

            let left_value = eval_expr(left, environment, output, call_depth)?;
            let right_value = eval_expr(right, environment, output, call_depth)?;
            eval_binary(*op, left_value, right_value, *span)
        }
        Expr::Call { callee, args, span } => {
            let arg_values: Result<Vec<_>, _> = args
                .iter()
                .map(|arg| eval_expr(arg, environment, output, call_depth))
                .collect();
            let arg_values = arg_values?;
            if let Expr::Identifier(name) = callee.as_ref() {
                match name.as_str() {
                    "打印" => {
                        if arg_values.len() != 1 {
                            return Err(RuntimeError {
                                span: *span,
                                message: "打印 expects 1 argument".to_string(),
                            });
                        }
                        output.push(value_string(&arg_values[0]));
                        return Ok(Value::Nil);
                    }
                    "str" => {
                        if arg_values.len() != 1 {
                            return Err(RuntimeError {
                                span: *span,
                                message: "str expects 1 argument".to_string(),
                            });
                        }
                        return Ok(Value::String(value_string(&arg_values[0])));
                    }
                    _ => {}
                }
            }
            if call_depth >= 1000 {
                return Err(RuntimeError {
                    span: *span,
                    message: "call depth limit exceeded".to_string(),
                });
            }
            let callee_value = eval_expr(callee, environment, output, call_depth)?;
            match callee_value {
                Value::Function(function) => {
                    call_function(function, arg_values, output, call_depth + 1, *span)
                }
                value => Err(RuntimeError {
                    span: *span,
                    message: format!("cannot call {}", type_name(&value)),
                }),
            }
        }
    }
}

fn call_function(
    function: Rc<FunctionValue>,
    args: Vec<Value>,
    output: &mut Vec<String>,
    call_depth: usize,
    span: Span,
) -> Result<Value, RuntimeError> {
    if args.len() != function.params.len() {
        return Err(RuntimeError {
            span,
            message: format!(
                "function '{}' expects {} arguments, got {}",
                function.name,
                function.params.len(),
                args.len()
            ),
        });
    }
    let call_environment = Environment::new(Some(function.closure.clone()));
    for (name, value) in function.params.iter().zip(args) {
        call_environment.declare(name, value, Span::new(1, 1))?;
    }
    match eval_block(&function.body, &call_environment, output, call_depth)? {
        Flow::Return(value) => Ok(value),
        Flow::Next => Ok(Value::Nil),
    }
}

fn require_bool(value: Value, span: Span, operator: &str) -> Result<bool, RuntimeError> {
    match value {
        Value::Bool(value) => Ok(value),
        value => Err(RuntimeError {
            span,
            message: format!(
                "operator {operator} requires bool, got {}",
                type_name(&value)
            ),
        }),
    }
}

fn eval_binary(op: BinaryOp, left: Value, right: Value, span: Span) -> Result<Value, RuntimeError> {
    match op {
        BinaryOp::And | BinaryOp::Or => unreachable!(),
        BinaryOp::Equal => Ok(Value::Bool(left == right)),
        BinaryOp::NotEqual => Ok(Value::Bool(left != right)),
        BinaryOp::Less | BinaryOp::LessEqual | BinaryOp::Greater | BinaryOp::GreaterEqual => {
            let result = compare_numbers(op, &left, &right, span)?;
            Ok(Value::Bool(result))
        }
        BinaryOp::Add => match (&left, &right) {
            (Value::Int(_), Value::String(_))
            | (Value::String(_), Value::Int(_))
            | (Value::Float(_), Value::String(_))
            | (Value::String(_), Value::Float(_))
            | (Value::Bool(_), Value::String(_))
            | (Value::String(_), Value::Bool(_))
            | (Value::Nil, Value::String(_))
            | (Value::String(_), Value::Nil)
            | (Value::Function(_), Value::String(_))
            | (Value::String(_), Value::Function(_)) => Err(RuntimeError {
                span,
                message: format!("cannot add {} and {}", type_name(&left), type_name(&right)),
            }),
            (Value::String(left), Value::String(right)) => {
                Ok(Value::String(format!("{left}{right}")))
            }
            _ => numeric_binary(op, left, right, span),
        },
        _ => numeric_binary(op, left, right, span),
    }
}

fn comparison_name(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        _ => "",
    }
}

fn compare_numbers(
    op: BinaryOp,
    left: &Value,
    right: &Value,
    span: Span,
) -> Result<bool, RuntimeError> {
    let operator = comparison_name(op);
    let left_float;
    let right_float;
    let result = match (left, right) {
        (Value::Int(left), Value::Int(right)) => match op {
            BinaryOp::Less => left < right,
            BinaryOp::LessEqual => left <= right,
            BinaryOp::Greater => left > right,
            BinaryOp::GreaterEqual => left >= right,
            _ => unreachable!(),
        },
        (Value::Int(left), Value::Float(right)) => {
            left_float = *left as f64;
            match op {
                BinaryOp::Less => left_float < *right,
                BinaryOp::LessEqual => left_float <= *right,
                BinaryOp::Greater => left_float > *right,
                BinaryOp::GreaterEqual => left_float >= *right,
                _ => unreachable!(),
            }
        }
        (Value::Float(left), Value::Int(right)) => {
            right_float = *right as f64;
            match op {
                BinaryOp::Less => *left < right_float,
                BinaryOp::LessEqual => *left <= right_float,
                BinaryOp::Greater => *left > right_float,
                BinaryOp::GreaterEqual => *left >= right_float,
                _ => unreachable!(),
            }
        }
        (Value::Float(left), Value::Float(right)) => match op {
            BinaryOp::Less => left < right,
            BinaryOp::LessEqual => left <= right,
            BinaryOp::Greater => left > right,
            BinaryOp::GreaterEqual => left >= right,
            _ => unreachable!(),
        },
        _ => {
            return Err(RuntimeError {
                span,
                message: format!(
                    "operator {operator} requires numbers, got {} and {}",
                    type_name(left),
                    type_name(right)
                ),
            })
        }
    };
    Ok(result)
}

fn numeric_binary(
    op: BinaryOp,
    left: Value,
    right: Value,
    span: Span,
) -> Result<Value, RuntimeError> {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => match op {
            BinaryOp::Add => checked_int(left.checked_add(right), span),
            BinaryOp::Subtract => checked_int(left.checked_sub(right), span),
            BinaryOp::Multiply => checked_int(left.checked_mul(right), span),
            BinaryOp::Divide => {
                if right == 0 {
                    Err(RuntimeError {
                        span,
                        message: "division by zero".to_string(),
                    })
                } else {
                    checked_int(left.checked_div(right), span)
                }
            }
            BinaryOp::Modulo => {
                if right == 0 {
                    Err(RuntimeError {
                        span,
                        message: "modulo by zero".to_string(),
                    })
                } else {
                    checked_int(left.checked_rem(right), span)
                }
            }
            _ => Err(RuntimeError {
                span,
                message: "invalid numeric operation".to_string(),
            }),
        },
        (Value::Int(left), Value::Float(right)) => float_binary(op, left as f64, right, span),
        (Value::Float(left), Value::Int(right)) => float_binary(op, left, right as f64, span),
        (Value::Float(left), Value::Float(right)) => float_binary(op, left, right, span),
        (left, right) => Err(RuntimeError {
            span,
            message: format!(
                "cannot {} {} and {}",
                operator_name(op),
                type_name(&left),
                type_name(&right)
            ),
        }),
    }
}

fn checked_int(value: Option<i64>, span: Span) -> Result<Value, RuntimeError> {
    value.map(Value::Int).ok_or_else(|| RuntimeError {
        span,
        message: "integer overflow".to_string(),
    })
}

fn float_binary(op: BinaryOp, left: f64, right: f64, span: Span) -> Result<Value, RuntimeError> {
    if matches!(op, BinaryOp::Divide | BinaryOp::Modulo) && right == 0.0 {
        let message = if op == BinaryOp::Divide {
            "division by zero"
        } else {
            "modulo by zero"
        };
        return Err(RuntimeError {
            span,
            message: message.to_string(),
        });
    }
    let value = match op {
        BinaryOp::Add => left + right,
        BinaryOp::Subtract => left - right,
        BinaryOp::Multiply => left * right,
        BinaryOp::Divide => left / right,
        BinaryOp::Modulo => left % right,
        _ => unreachable!(),
    };
    Ok(Value::Float(value))
}

fn operator_name(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "add",
        BinaryOp::Subtract => "subtract",
        BinaryOp::Multiply => "multiply",
        BinaryOp::Divide => "divide",
        BinaryOp::Modulo => "modulo",
        _ => "apply",
    }
}

fn expr_span_placeholder() -> Span {
    Span::new(1, 1)
}

fn expr_span(expr: &Expr) -> Span {
    match expr {
        Expr::Unary { span, .. } | Expr::Binary { span, .. } | Expr::Call { span, .. } => *span,
        Expr::Int(_)
        | Expr::Float(_)
        | Expr::String(_)
        | Expr::Bool(_)
        | Expr::Nil
        | Expr::Identifier(_) => Span::new(1, 1),
    }
}
