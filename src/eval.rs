use std::error::Error;

use crate::builtins::BuiltinFunction;
use crate::error::CarlaeError;
use crate::expr::Expr;
use crate::interpreter::Interpreter;
use crate::object::CarlaeObject;
use crate::token::{Token, TokenKind};

impl Interpreter {
    pub fn evaluate(&mut self, expr: &Expr) -> Result<CarlaeObject, CarlaeError> {
        match expr {
            Expr::Literal { value, token } => Ok(value.into()),
            Expr::Unary { operator, right } => self.eval_unary(operator, right),
            Expr::Binary {
                left,
                operator,
                right,
            } => self.eval_binary(left, operator, right),
            Expr::Logical {
                left,
                operator,
                right,
            } => self.eval_logical(left, operator, right),
            Expr::Grouping(e) => self.evaluate(e),
            Expr::Variable(t) => self.env.borrow().get(t).cloned(),
            Expr::Call {
                callee,
                args,
                paren,
            } => self.eval_call(callee, args, paren),
        }
    }

    fn eval_unary(&mut self, operator: &Token, right: &Expr) -> Result<CarlaeObject, CarlaeError> {
        let operand = self.evaluate(right)?;

        match (&operator.kind, operand) {
            (TokenKind::Minus, CarlaeObject::Number(n)) => Ok(CarlaeObject::Number(-n)),
            (TokenKind::Minus, b @ CarlaeObject::Boolean(_)) => {
                Ok(CarlaeObject::Number(-b.as_number()?))
            }
            (TokenKind::Minus, val) => Err(CarlaeError::Evaluation(format!(
                "[Line {}]: Bad operand type for unary -: '{val}'",
                operator.line
            ))),
            (TokenKind::Not, val) => Ok(CarlaeObject::Boolean(!val.is_truthy())),
            (k, _) => Err(CarlaeError::Evaluation(format!(
                "[Line {}]: Invalid unary operator: {k:?}",
                operator.line
            ))),
        }
    }

    fn eval_binary(
        &mut self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<CarlaeObject, CarlaeError> {
        let left = self.evaluate(left)?;
        let right = self.evaluate(right)?;

        match &operator.kind {
            TokenKind::Plus => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Number(x + y))
                }
                (CarlaeObject::Number(x), b @ CarlaeObject::Boolean(_))
                | (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(x)) => {
                    Ok(CarlaeObject::Number(x + b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Number(b.as_number()? + c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::String(t)) => {
                    Ok(CarlaeObject::String(format!("{s}{t}")))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator +: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::Minus => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Number(x - y))
                }
                (CarlaeObject::Number(x), b @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Number(x - b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(x)) => {
                    Ok(CarlaeObject::Number(b.as_number()? - x))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Number(b.as_number()? - c.as_number()?))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator -: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::Star => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Number(x * y))
                }
                (CarlaeObject::Number(x), b @ CarlaeObject::Boolean(_))
                | (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(x)) => {
                    Ok(CarlaeObject::Number(x * b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Number(b.as_number()? * c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::Number(n))
                | (CarlaeObject::Number(n), CarlaeObject::String(s)) => {
                    if n.fract() == 0.0 {
                        Ok(CarlaeObject::String(s.repeat(n as usize)))
                    } else {
                        Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: Can't multiply strings by fractional numbers",
                            operator.line
                        )))
                    }
                }
                (CarlaeObject::String(s), b @ CarlaeObject::Boolean(_))
                | (b @ CarlaeObject::Boolean(_), CarlaeObject::String(s)) => {
                    Ok(CarlaeObject::String(s.repeat(b.as_number()? as usize)))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator *: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::Slash => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    if y == 0.0 {
                        Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: Cannot divide by zero",
                            operator.line
                        )))
                    } else {
                        Ok(CarlaeObject::Number(x / y))
                    }
                }
                (CarlaeObject::Number(x), b @ CarlaeObject::Boolean(p)) => {
                    if !p {
                        Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: Cannot divide by {b} == zero",
                            operator.line
                        )))
                    } else {
                        Ok(CarlaeObject::Number(x / b.as_number()?))
                    }
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(x)) => {
                    if x == 0.0 {
                        Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: Cannot divide by zero",
                            operator.line
                        )))
                    } else {
                        Ok(CarlaeObject::Number(b.as_number()? / x))
                    }
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(p)) => {
                    if !p {
                        Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: Cannot divide by {c} == zero",
                            operator.line
                        )))
                    } else {
                        Ok(CarlaeObject::Number(b.as_number()? / c.as_number()?))
                    }
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator /: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::EqualEqual => match (left, right) {
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_))
                | (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(n == b.as_number()?))
                }
                (x, y) => Ok(CarlaeObject::Boolean(x == y)),
            },
            TokenKind::BangEqual => match (left, right) {
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_))
                | (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(n != b.as_number()?))
                }
                (x, y) => Ok(CarlaeObject::Boolean(x != y)),
            },
            TokenKind::Greater => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Boolean(x > y))
                }
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(n > b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? > n))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? > c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::String(t)) => {
                    Ok(CarlaeObject::Boolean(s > t))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator >: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::GreaterEqual => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Boolean(x >= y))
                }
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(n >= b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? >= n))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? >= c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::String(t)) => {
                    Ok(CarlaeObject::Boolean(s >= t))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator >=: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::Less => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Boolean(x < y))
                }
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(n < b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? < n))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? < c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::String(t)) => {
                    Ok(CarlaeObject::Boolean(s < t))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator <: {x}, {y}",
                    operator.line
                ))),
            },
            TokenKind::LessEqual => match (left, right) {
                (CarlaeObject::Number(x), CarlaeObject::Number(y)) => {
                    Ok(CarlaeObject::Boolean(x <= y))
                }
                (CarlaeObject::Number(n), b @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(n <= b.as_number()?))
                }
                (b @ CarlaeObject::Boolean(_), CarlaeObject::Number(n)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? <= n))
                }
                (b @ CarlaeObject::Boolean(_), c @ CarlaeObject::Boolean(_)) => {
                    Ok(CarlaeObject::Boolean(b.as_number()? <= c.as_number()?))
                }
                (CarlaeObject::String(s), CarlaeObject::String(t)) => {
                    Ok(CarlaeObject::Boolean(s <= t))
                }
                (x, y) => Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: Invalid arguments to binary operator <=: {x}, {y}",
                    operator.line
                ))),
            },
            k => Err(CarlaeError::Evaluation(format!(
                "[Line {}]: Invalid binary operator: {k:?}",
                operator.line
            ))),
        }
    }

    fn eval_logical(
        &mut self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<CarlaeObject, CarlaeError> {
        let left = self.evaluate(left)?;

        match &operator.kind {
            TokenKind::Or => {
                if left.is_truthy() {
                    Ok(left)
                } else {
                    Ok(self.evaluate(right)?)
                }
            }
            TokenKind::And => {
                if !left.is_truthy() {
                    Ok(left)
                } else {
                    Ok(self.evaluate(right)?)
                }
            }
            k => Err(CarlaeError::Evaluation(format!(
                "[Line {}]: Invalid logical operator: {k:?}",
                operator.line
            ))),
        }
    }

    fn eval_call(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        paren: &Token,
    ) -> Result<CarlaeObject, CarlaeError> {
        let callee = self.evaluate(callee)?;
        let args = args
            .iter()
            .map(|a| self.evaluate(a))
            .collect::<Result<Vec<CarlaeObject>, CarlaeError>>()?;

        match callee {
            CarlaeObject::Function(f) => {
                if args.len() == f.arity() {
                    f.call(args, self)
                } else {
                    Err(CarlaeError::Evaluation(format!(
                        "[Line {}]: Function expected {} args but received {}",
                        paren.line,
                        f.arity(),
                        args.len()
                    )))
                }
            }
            CarlaeObject::Builtin(b) => self.call_builtin(b, args, paren),
            _ => Err(CarlaeError::Evaluation(format!(
                "[Line {}]: `{}` is not callable",
                paren.line, callee
            ))),
        }
    }

    fn call_builtin(
        &self,
        b: BuiltinFunction,
        args: Vec<CarlaeObject>,
        paren: &Token,
    ) -> Result<CarlaeObject, CarlaeError> {
        if args.len() != b.arity() {
            return Err(CarlaeError::Evaluation(format!(
                "[Line {}]: Built-function {b} expected {} args but received {}",
                paren.line,
                b.arity(),
                args.len()
            )));
        }

        let res: Result<CarlaeObject, Box<dyn Error>> = match b {
            BuiltinFunction::Clock => BuiltinFunction::clock()
                .map(|x| x.into())
                .map_err(|e| e.into()),
            BuiltinFunction::NthPolygonal => match (&args[0], &args[1]) {
                (CarlaeObject::Number(n), CarlaeObject::Boolean(square)) => {
                    let n = if n.is_sign_positive() && n - n.floor() == 0.0 {
                        *n as usize
                    } else {
                        return Err(CarlaeError::Evaluation(format!(
                            "[Line {}]: {b} requires a whole number for n",
                            paren.line
                        )));
                    };
                    BuiltinFunction::nth_polygonal(n, *square)
                        .map(|x| x.into())
                        .map_err(|e| e.into())
                }
                (first, second) => {
                    return Err(CarlaeError::Evaluation(format!(
                        "[Line {}]: {b} expects args number, boolean, but received {first}, {second}",
                        paren.line
                    )));
                }
            },
        };

        res.map_err(|e| {
            CarlaeError::Evaluation(format!(
                "[Line {}]: Built-in function {b} returned error: {e}",
                paren.line
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::expr::LiteralValue;
    use crate::object::CarlaeObject;

    use super::*;

    fn number(value: f64) -> Expr {
        Expr::Literal {
            value: LiteralValue::Number(value),
            token: Token::new(TokenKind::Number(value), value.to_string(), 1),
        }
    }

    fn boolean(value: bool) -> Expr {
        let (kind, lexeme) = if value {
            (TokenKind::True, "True")
        } else {
            (TokenKind::False, "False")
        };
        Expr::Literal {
            value: LiteralValue::Boolean(value),
            token: Token::new(kind, lexeme.into(), 1),
        }
    }

    fn string(value: &str) -> Expr {
        Expr::Literal {
            value: LiteralValue::String(value.into()),
            token: Token::new(TokenKind::String(value.into()), format!("\"{value}\""), 1),
        }
    }

    fn unary(kind: TokenKind, lexeme: &str, right: Expr) -> Expr {
        Expr::Unary {
            operator: Token::new(kind, lexeme.into(), 1),
            right: Box::new(right),
        }
    }

    fn binary(left: Expr, kind: TokenKind, lexeme: &str, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator: Token::new(kind, lexeme.into(), 1),
            right: Box::new(right),
        }
    }

    fn logical(left: Expr, kind: TokenKind, lexeme: &str, right: Expr) -> Expr {
        Expr::Logical {
            left: Box::new(left),
            operator: Token::new(kind, lexeme.into(), 1),
            right: Box::new(right),
        }
    }

    #[test]
    fn evals_trivial_arithmetic() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            number(1.0),
            TokenKind::Plus,
            "+",
            number(2.0),
        )));
        let expected = CarlaeObject::Number(3.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_number_arithmetic_with_all_binary_ops() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            binary(
                binary(
                    binary(number(8.0), TokenKind::Plus, "+", number(4.0)),
                    TokenKind::Star,
                    "*",
                    number(3.0),
                ),
                TokenKind::Slash,
                "/",
                number(2.0),
            ),
            TokenKind::Minus,
            "-",
            number(5.0),
        )));
        let expected = CarlaeObject::Number(13.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_arithmetic_with_numbers_and_bools() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            binary(
                binary(
                    binary(number(10.0), TokenKind::Minus, "-", boolean(true)),
                    TokenKind::Star,
                    "*",
                    binary(boolean(false), TokenKind::Plus, "+", number(2.0)),
                ),
                TokenKind::Slash,
                "/",
                boolean(true),
            ),
            TokenKind::Plus,
            "+",
            binary(boolean(true), TokenKind::Star, "*", boolean(false)),
        )));
        let expected = CarlaeObject::Number(18.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_string_arithmetic() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            binary(
                binary(
                    binary(string("Car"), TokenKind::Plus, "+", string("lae")),
                    TokenKind::Star,
                    "*",
                    number(2.0),
                ),
                TokenKind::Plus,
                "+",
                binary(string("!"), TokenKind::Star, "*", boolean(true)),
            ),
            TokenKind::Plus,
            "+",
            binary(boolean(false), TokenKind::Star, "*", string("unused")),
        )));
        let expected = CarlaeObject::String("CarlaeCarlae!".into());

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_equality_between_numbers() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            binary(number(1.0), TokenKind::Plus, "+", number(2.0)),
            TokenKind::EqualEqual,
            "==",
            binary(number(6.0), TokenKind::Slash, "/", number(2.0)),
        )));
        let expected = CarlaeObject::Boolean(true);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_greater_than_between_strings() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            string("cat"),
            TokenKind::Greater,
            ">",
            string("car"),
        )));
        let expected = CarlaeObject::Boolean(true);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn evals_not_per_truthiness() {
        let mut itpr = Interpreter::new();
        let cases = [
            (boolean(true), CarlaeObject::Boolean(false)),
            (boolean(false), CarlaeObject::Boolean(true)),
            (number(0.0), CarlaeObject::Boolean(true)),
            (number(-88.0), CarlaeObject::Boolean(false)),
            (string(""), CarlaeObject::Boolean(true)),
            (string("hello"), CarlaeObject::Boolean(false)),
            (
                Expr::Literal {
                    value: LiteralValue::None,
                    token: Token::new(TokenKind::None, "None".into(), 1),
                },
                CarlaeObject::Boolean(true),
            ),
        ];

        for (operand, expected) in cases {
            let expr = unary(TokenKind::Not, "not", operand);

            let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

            assert_eq!(eval, expected);
        }
    }

    #[test]
    fn evals_repeated_not() {
        let mut itpr = Interpreter::new();
        let expr = unary(
            TokenKind::Not,
            "not",
            unary(TokenKind::Not, "not", string("hello")),
        );
        let expected = CarlaeObject::Boolean(true);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn or_returns_left_when_both_operands_are_truthy() {
        let mut itpr = Interpreter::new();
        let expr = logical(string("cat"), TokenKind::Or, "or", number(1.0));
        let expected = CarlaeObject::String("cat".into());

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn or_returns_right_when_both_operands_are_falsey() {
        let mut itpr = Interpreter::new();
        let expr = logical(string(""), TokenKind::Or, "or", number(0.0));
        let expected = CarlaeObject::Number(0.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn and_returns_left_when_left_is_falsey() {
        let mut itpr = Interpreter::new();
        let expr = logical(number(0.0), TokenKind::And, "and", string("cat"));
        let expected = CarlaeObject::Number(0.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn and_returns_right_when_both_operands_are_truthy() {
        let mut itpr = Interpreter::new();
        let expr = logical(string("cat"), TokenKind::And, "and", number(1.0));
        let expected = CarlaeObject::Number(1.0);

        let eval = itpr.evaluate(&expr).expect("Expression is evaluated");

        assert_eq!(eval, expected);
    }

    #[test]
    fn refuses_divide_by_zero() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            number(1.0),
            TokenKind::Slash,
            "/",
            number(0.0),
        )));
        let expected = "divide by zero";

        let result = itpr.evaluate(&expr);

        assert!(matches!(
            result,
            Err(CarlaeError::Evaluation(message))
            if message.to_lowercase().contains(expected)
        ));
    }

    #[test]
    fn refuses_divide_by_false() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            number(1.0),
            TokenKind::Slash,
            "/",
            boolean(false),
        )));
        let expected = "divide by false";

        let result = itpr.evaluate(&expr);

        assert!(matches!(
            result,
            Err(CarlaeError::Evaluation(message))
            if message.to_lowercase().contains(expected)
        ));
    }

    #[test]
    fn refuses_string_multiplication_by_fraction() {
        let mut itpr = Interpreter::new();
        let expr = Expr::Grouping(Box::new(binary(
            string("Carlae"),
            TokenKind::Star,
            "*",
            number(1.5),
        )));
        let expected = "fractional numbers";

        let result = itpr.evaluate(&expr);

        assert!(matches!(
            result,
            Err(CarlaeError::Evaluation(message))
            if message.to_lowercase().contains(expected)
        ));
    }
}
