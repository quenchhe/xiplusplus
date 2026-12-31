use xiplusplus::evaluator::evaluate;
use xiplusplus::lexer::lex;
use xiplusplus::parser::parse;

fn run(source: &str) -> Result<Vec<String>, String> {
    let tokens = lex(source).map_err(|error| {
        format!(
            "{}:{}: {}",
            error.span.line, error.span.column, error.message
        )
    })?;
    let statements = parse(&tokens).map_err(|error| {
        format!(
            "{}:{}: {}",
            error.span.line, error.span.column, error.message
        )
    })?;
    evaluate(&statements).map_err(|error| {
        format!(
            "{}:{}: {}",
            error.span.line, error.span.column, error.message
        )
    })
}

#[test]
fn arithmetic_acceptance() {
    let output = run(r#"打印(1 + 2 * 3);打印(7 / 2);打印(7.0 / 2);打印("x" + "++");"#).unwrap();
    assert_eq!(output, vec!["7", "3", "3.5", "x++"]);
}

#[test]
fn recursion_acceptance() {
    let output = run(r#"fn factorial(n) { 如果 n <= 1 { 返回 1; } 返回 n * factorial(n - 1); } 打印(factorial(5));"#).unwrap();
    assert_eq!(output, vec!["120"]);
}

#[test]
fn loop_acceptance() {
    let output =
        run(r#"let i=1; let sum=0; 当 i <= 10 { sum=sum+i; i=i+1; } 打印("sum: " + str(sum));"#)
            .unwrap();
    assert_eq!(output, vec!["sum: 55"]);
}

#[test]
fn closure_acceptance() {
    let output = run(r#"fn counter() { let count=0; fn next() { count=count+1; 返回 count; } 返回 next; } let c=counter(); 打印(c()); 打印(c());"#).unwrap();
    assert_eq!(output, vec!["1", "2"]);
}

#[test]
fn runtime_error_has_span() {
    let error = run("let x = 1;\n打印(x + \"a\");").unwrap_err();
    assert_eq!(error, "1:1: cannot add int and string");
}

#[test]
fn short_circuit_and_while_require_bool() {
    assert_eq!(run(r#"打印(true 或 (1 + "a")); "#).unwrap(), vec!["true"]);
    let error = run("当 1 {}").unwrap_err();
    assert!(error.contains("while condition must be bool"));
}

#[test]
fn return_outside_function_is_syntax_error() {
    let error = run("返回 1;").unwrap_err();
    assert!(error.contains("return outside function"));
}
