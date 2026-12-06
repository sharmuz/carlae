use std::rc::Rc;

use crate::chunk::{Chunk, OpCode};
use crate::error::CarlaeError;
use crate::expr::{Expr, LiteralValue};
use crate::stmt::{self, Assignment, IfClause, PrintConfig, PrintMode, Stmt, WhileClause};
use crate::token::{Token, TokenKind};
use crate::value::Value;

pub struct Compiler {
    locals: Vec<Local>,
    scope_depth: usize,
    dump_code: bool,
}

struct Local {
    name: Token,
    depth: usize,
}

impl Compiler {
    pub fn new(dump_code: bool) -> Self {
        Compiler {
            locals: Vec::new(),
            scope_depth: 0,
            dump_code,
        }
    }

    pub fn compile(&mut self, ast: Vec<Stmt>) -> Result<Chunk, CarlaeError> {
        let mut chunk = Chunk::new();

        for stmt in ast.iter() {
            self.statement(&mut chunk, stmt)?;
        }
        let line = chunk.lines.last().unwrap_or(&0);
        chunk.add_op(OpCode::Return, *line);

        if self.dump_code {
            println!("{chunk}")
        }
        Ok(chunk)
    }

    fn statement(&mut self, chunk: &mut Chunk, stmt: &Stmt) -> Result<(), CarlaeError> {
        match stmt {
            Stmt::If(clause) => self.if_stmt(chunk, clause),
            Stmt::While(clause) => self.while_stmt(chunk, clause),
            Stmt::Print(cfg) => self.print_stmt(chunk, cfg),
            Stmt::Expression(expr) => self.expression_stmt(chunk, expr),
            Stmt::Variable(Assignment { name, initializer }) => {
                self.assignment_stmt(chunk, name, initializer)
            }
            s => Err(CarlaeError::Compile(format!("Unknown statement {s}"))),
        }
    }

    fn if_stmt(&mut self, chunk: &mut Chunk, clause: &IfClause) -> Result<(), CarlaeError> {
        self.expression(chunk, &clause.cond)?;
        let jumpif_idx = self.jump(chunk, OpCode::JumpIfFalse(chunk.code.len() + 3))?;
        chunk.add_op(OpCode::Pop, *chunk.lines.last().unwrap_or(&0));
        for stmt in &clause.then {
            self.statement(chunk, stmt)?;
        }

        let jump_idx = self.jump(chunk, OpCode::Jump(chunk.code.len() + 2))?;
        chunk.add_op(OpCode::Pop, *chunk.lines.last().unwrap_or(&0));
        chunk.code[jumpif_idx] = OpCode::JumpIfFalse(chunk.code.len() - 1);
        if let Some(else_stmts) = &clause.r#else {
            for stmt in else_stmts {
                self.statement(chunk, stmt)?;
            }
        }
        chunk.code[jump_idx] = OpCode::Jump(chunk.code.len());

        Ok(())
    }

    fn while_stmt(&mut self, chunk: &mut Chunk, clause: &WhileClause) -> Result<(), CarlaeError> {
        let cond_idx = chunk.code.len();
        self.expression(chunk, &clause.cond)?;
        let jumpif_idx = self.jump(chunk, OpCode::JumpIfFalse(chunk.code.len() + 2))?;
        chunk.add_op(OpCode::Pop, *chunk.lines.last().unwrap_or(&0));

        for stmt in &clause.body {
            self.statement(chunk, stmt)?;
        }
        chunk.add_op(OpCode::Jump(cond_idx), *chunk.lines.last().unwrap_or(&0));
        chunk.code[jumpif_idx] = OpCode::JumpIfFalse(chunk.code.len());
        chunk.add_op(OpCode::Pop, *chunk.lines.last().unwrap_or(&0));

        Ok(())
    }

    fn jump(&self, chunk: &mut Chunk, op: OpCode) -> Result<usize, CarlaeError> {
        let line = *chunk.lines.last().unwrap_or(&0);
        let op = match op {
            OpCode::Jump(_) | OpCode::JumpIfFalse(_) | OpCode::JumpIfTrue(_) => op,
            _ => {
                return Err(CarlaeError::Compile(format!(
                    "[Line {line}]: Expected valid Jump opcode to be used."
                )));
            }
        };
        chunk.add_op(op, line);

        Ok(chunk.code.len() - 1)
    }

    fn print_stmt(&self, chunk: &mut Chunk, cfg: &PrintConfig) -> Result<(), CarlaeError> {
        for expr in &cfg.exprs {
            self.expression(chunk, expr)?;
        }
        let n = cfg.exprs.len();
        match cfg.mode {
            PrintMode::FinalNewline => chunk.add_op(OpCode::Println(n), cfg.keyword.line),
            PrintMode::NoNewline => chunk.add_op(OpCode::Print(n), cfg.keyword.line),
        }

        Ok(())
    }

    fn expression_stmt(&self, chunk: &mut Chunk, expr: &Expr) -> Result<(), CarlaeError> {
        self.expression(chunk, expr)?;
        let line = chunk.lines.last().unwrap_or(&0);
        chunk.add_op(OpCode::Pop, *line);
        Ok(())
    }

    fn assignment_stmt(
        &mut self,
        chunk: &mut Chunk,
        name: &Token,
        initializer: &Expr,
    ) -> Result<(), CarlaeError> {
        self.expression(chunk, initializer)?;

        if self.scope_depth >= 1 {
            let local = Local {
                name: name.to_owned(),
                depth: self.scope_depth,
            };
            let idx = if let Some(idx) = self
                .locals
                .iter()
                .rev()
                .position(|l| (l.depth == self.scope_depth) && (l.name.lexeme == name.lexeme))
            {
                let idx = self.locals.len() - (idx + 1);
                self.locals[idx] = local;
                idx
            } else {
                self.locals.push(local);
                self.locals.len() - 1
            };
            chunk.add_op(OpCode::SetLocal(idx), name.line);
        } else {
            let idx = chunk.add_constant(Value::String(Rc::new(name.lexeme.to_owned())));
            chunk.add_op(OpCode::SetGlobal(idx), name.line);
        }

        Ok(())
    }

    fn expression(&self, chunk: &mut Chunk, expr: &Expr) -> Result<(), CarlaeError> {
        match expr {
            Expr::Literal { value, token } => self.literal(chunk, value, token),
            Expr::Unary { operator, right } => self.unary(chunk, operator, right),
            Expr::Binary {
                left,
                operator,
                right,
            } => self.binary(chunk, left, operator, right),
            Expr::Logical {
                left,
                operator,
                right,
            } => self.logical(chunk, left, operator, right),
            Expr::Grouping(expr) => self.expression(chunk, expr),
            Expr::Variable(token) => self.variable(chunk, token),
            e => Err(CarlaeError::Compile(format!("Unknown expression {e}"))),
        }
    }

    fn unary(&self, chunk: &mut Chunk, operator: &Token, right: &Expr) -> Result<(), CarlaeError> {
        self.expression(chunk, right)?;

        match &operator.kind {
            TokenKind::Minus => chunk.add_op(OpCode::Negate, operator.line),
            TokenKind::Not => chunk.add_op(OpCode::Not, operator.line),
            op => {
                return Err(CarlaeError::Compile(format!(
                    "[Line {}]: Invalid unary operator {op:?}.",
                    operator.line
                )));
            }
        };

        Ok(())
    }

    fn binary(
        &self,
        chunk: &mut Chunk,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<(), CarlaeError> {
        self.expression(chunk, left)?;
        self.expression(chunk, right)?;

        match &operator.kind {
            TokenKind::Plus => chunk.add_op(OpCode::Add, operator.line),
            TokenKind::Minus => chunk.add_op(OpCode::Subtract, operator.line),
            TokenKind::Star => chunk.add_op(OpCode::Multiply, operator.line),
            TokenKind::Slash => chunk.add_op(OpCode::Divide, operator.line),
            TokenKind::EqualEqual => chunk.add_op(OpCode::Equal, operator.line),
            TokenKind::BangEqual => {
                chunk.add_op(OpCode::Equal, operator.line);
                chunk.add_op(OpCode::Not, operator.line);
            }
            TokenKind::Greater => chunk.add_op(OpCode::Greater, operator.line),
            TokenKind::GreaterEqual => {
                chunk.add_op(OpCode::Less, operator.line);
                chunk.add_op(OpCode::Not, operator.line);
            }
            TokenKind::Less => chunk.add_op(OpCode::Less, operator.line),
            TokenKind::LessEqual => {
                chunk.add_op(OpCode::Greater, operator.line);
                chunk.add_op(OpCode::Not, operator.line);
            }
            op => {
                return Err(CarlaeError::Compile(format!(
                    "[Line {}]: Invalid binary operator {op:?}.",
                    operator.line
                )));
            }
        };

        Ok(())
    }

    fn logical(
        &self,
        chunk: &mut Chunk,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<(), CarlaeError> {
        self.expression(chunk, left)?;

        match &operator.kind {
            TokenKind::And => {
                let jump_idx = self.jump(chunk, OpCode::JumpIfFalse(chunk.code.len() + 2))?;
                chunk.add_op(OpCode::Pop, operator.line);
                let res = self.expression(chunk, right);
                chunk.code[jump_idx] = OpCode::JumpIfFalse(chunk.code.len());
                res
            }
            TokenKind::Or => {
                let jump_idx = self.jump(chunk, OpCode::JumpIfTrue(chunk.code.len() + 2))?;
                chunk.add_op(OpCode::Pop, operator.line);
                let res = self.expression(chunk, right);
                chunk.code[jump_idx] = OpCode::JumpIfTrue(chunk.code.len());
                res
            }
            op => Err(CarlaeError::Compile(format!(
                "[Line {}]: Invalid logical operator {op:?}.",
                operator.line
            ))),
        }
    }

    fn literal(
        &self,
        chunk: &mut Chunk,
        val: &LiteralValue,
        token: &Token,
    ) -> Result<(), CarlaeError> {
        match val {
            LiteralValue::Number(n) => self.number(chunk, *n, token),
            LiteralValue::Boolean(true) => {
                chunk.add_op(OpCode::True, token.line);
                Ok(())
            }
            LiteralValue::Boolean(false) => {
                chunk.add_op(OpCode::False, token.line);
                Ok(())
            }
            LiteralValue::None => {
                chunk.add_op(OpCode::None, token.line);
                Ok(())
            }
            LiteralValue::String(s) => self.string(chunk, s, token),
            v => Err(CarlaeError::Compile(format!(
                "[Line {}]: Unknown literal value {v}",
                token.line
            ))),
        }
    }

    fn number(&self, chunk: &mut Chunk, n: f64, token: &Token) -> Result<(), CarlaeError> {
        let idx = chunk.add_constant(Value::Number(n));
        chunk.add_op(OpCode::Constant(idx), token.line);
        Ok(())
    }

    fn string(&self, chunk: &mut Chunk, s: &str, token: &Token) -> Result<(), CarlaeError> {
        let idx = chunk.add_constant(Value::String(Rc::new(s.to_string())));
        chunk.add_op(OpCode::Constant(idx), token.line);
        Ok(())
    }

    fn variable(&self, chunk: &mut Chunk, token: &Token) -> Result<(), CarlaeError> {
        // We want vm to favour retrieving var from stack if scope is local
        if (self.scope_depth >= 1)
            && let Some(idx) = self
                .locals
                .iter()
                .rev()
                .position(|l| (l.name.lexeme == token.lexeme) && (l.depth <= self.scope_depth))
        {
            let idx = self.locals.len() - (idx + 1);
            chunk.add_op(OpCode::GetLocal(idx), token.line);
            return Ok(());
        }
        // Otherwise fall back to global
        let idx = chunk.add_constant(Value::String(Rc::new(token.lexeme.to_owned())));
        chunk.add_op(OpCode::GetGlobal(idx), token.line);
        Ok(())
    }
}
