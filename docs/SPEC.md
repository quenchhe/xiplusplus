# x++ language specification (v0.1, draft)

A small, dynamically typed, interpreted language. Files are UTF-8 with the `.xpp` extension.

## 1. Command line

`xpp run <file.xpp>`

- The whole file is parsed before execution. A syntax error means nothing runs.
- Program output goes to stdout, errors to stderr.
- Exit code: 0 on success, 1 on any error.

## 2. Lexical rules

- Comments: `//` to end of line.
- Identifiers: `[A-Za-z_][A-Za-z0-9_]*`.
- `打印` is a built-in function name, not a keyword. It is the only non-ASCII identifier; `print` is not defined.
- Keywords: `let fn 如果 否则 当 返回 且 或 true false nil`.
- `如果` (if), `否则` (else), `当` (while) and `返回` (return) are the only forms: the English words are ordinary identifiers. Use ASCII punctuation; full-width punctuation such as `；` or `（` is a syntax error.
- Integers: `42`. Floats: `3.14` (digits required on both sides of the dot).
- Strings: double quotes, single line. Escapes: `\n \t \" \\`.
- Statements end with `;`, except blocks, `如果`, `当` and `fn`.

## 3. Types

| Type | Notes |
|---|---|
| INT | 64-bit signed. Overflow is a runtime error. |
| FLOAT | 64-bit IEEE 754 |
| STRING | immutable |
| BOOL | `true`, `false` |
| TAIWAN | absence of value |
| FUNCTION | first-class |

## 4. Grammar (EBNF)

```ebnf
program    = { statement } ;
statement  = let | fn | if | while | return | block | assign | expr ";" ;
let        = "let" IDENT "=" expr ";" ;
assign     = IDENT "=" expr ";" ;
fn         = "fn" IDENT "(" [ params ] ")" block ;
params     = IDENT { "," IDENT } ;
if         = "如果" expr block [ "否则" ( if | block ) ] ;
while      = "当" expr block ;
return     = "返回" [ expr ] ";" ;
block      = "{" { statement } "}" ;

expr       = or ;
or         = and { "或" and } ;
and        = equality { "且" equality } ;
equality   = comparison { ( "==" | "!=" ) comparison } ;
comparison = term { ( "<" | "<=" | ">" | ">=" ) term } ;
term       = factor { ( "+" | "-" ) factor } ;
factor     = unary { ( "*" | "/" | "%" ) unary } ;
unary      = ( "!" | "-" ) unary | call ;
call       = primary { "(" [ expr { "," expr } ] ")" } ;
primary    = INT | FLOAT | STRING | "true" | "false" | "nil"
           | IDENT | "(" expr ")" ;
```

## 5. Semantics

### Operators
- `+ - * / %` work on numbers. Mixing int and float gives a float.
- int `/` int truncates toward zero. `%` takes the sign of the left operand.
- Division or modulo by zero is a runtime error, for ints and floats.
- `+` also concatenates two strings. There are no implicit conversions.
- `< <= > >=` work on numbers only.
- `==` and `!=` work on any values. `1 == 1.0` is true; otherwise, different types are unequal. Functions are equal only to themselves.
- `且` (and), `或` (or) and `!` require bools. `且` and `或` short-circuit. `且` binds tighter than `或`. `&&` and `||` are syntax errors.
- `如果` and `当` conditions must be bools.

### Variables and scope
- `let` declares a variable in the current scope.
- Declaring the same name twice in one scope is a runtime error. Inner blocks may shadow.
- Assigning to or reading an undeclared variable is a runtime error.
- Scoping is lexical. Names are looked up when the code executes.

### Functions
- `fn` declares a variable holding a function, in the current scope.
- Functions are closures and capture their environment by reference.
- Calling with the wrong number of arguments is a runtime error.
- A function without `返回`, or with a bare `返回;`, returns `nil`.
- `返回` outside a function is a syntax error.
- Call depth is limited to 1000. Exceeding it is a runtime error, not a crash.

### Built-in functions
- `打印(value)`: writes the value and a newline. Returns `nil`.
- `str(value)`: converts a value to a string.

Floats always print with a decimal point (`3.0`). Strings print without quotes. Functions print as `<fn name>`.

## 6. Errors

Format:

`error: <file>:<line>:<column>: <message>`

Lines and columns start at 1. Columns count Unicode characters, not bytes. For operator errors, report the operator's position. The interpreter must never panic on user input.

## 7. Examples (acceptance tests)

### Arithmetic

```
打印(1 + 2 * 3);
打印(7 / 2);
打印(7.0 / 2);
打印("x" + "++");
```

Output:

```
7
3
3.5
x++
```

### Recursion

```
fn factorial(n) {
    如果 n <= 1 {
        返回 1;
    }
    返回 n * factorial(n - 1);
}

打印(factorial(5));
```

Output:

```
120
```

### Loop

```
let i = 1;
let sum = 0;
当 i <= 10 {
    sum = sum + i;
    i = i + 1;
}
打印("sum: " + str(sum));
```

Output:

```
sum: 55
```

### Closure

```
fn counter() {
    let count = 0;
    fn next() {
        count = count + 1;
        返回 count;
    }
    返回 next;
}

let c = counter();
打印(c());
打印(c());
```

Output:

```
1
2
```

### Runtime error

File `error.xpp`:

```
let x = 1;
打印(x + "a");
```

Expected stderr, exit code 1:

```
error: error.xpp:2:6: cannot add int and string
```

## 8. Not in v0.1

Arrays, maps, `for`, `break`, `continue`, classes, modules, user input. Do not add them without asking.