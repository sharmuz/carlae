use std::rc::Rc;

use crate::chunk::OpCode;
use crate::error::CarlaeError;
use crate::expr::{Expr, LiteralValue};
use crate::stmt::{self, Assignment, FuncDef, IfClause, PrintConfig, PrintMode, Stmt, WhileClause};
use crate::token::{Token, TokenKind};
use crate::value::{CarlaeFunction, FunctionKind, Value};

pub struct Compiler {
    pub function: CarlaeFunction, // TODO: Handle return Chunk in compile
    kind: FunctionKind,
    locals: Vec<Local>,
    scope_depth: usize,
    dump_code: bool,
}

struct Local {
    name: Token,
    depth: usize,
}

impl Compiler {
    pub fn new(kind: FunctionKind, dump_code: bool) -> Self {
        let vm_reserved = Local {
            name: Token::new(TokenKind::Eof, "".into(), 0),
            depth: 0,
        };

        Compiler {
            function: CarlaeFunction::default(),
            kind,
            locals: vec![vm_reserved],
            scope_depth: 0,
            dump_code,
        }
    }

    pub fn compile(&mut self, ast: Vec<Stmt>) -> Result<(), CarlaeError> {
        for stmt in ast.iter() {
            self.statement(stmt)?;
        }

        let chunk = &mut self.function.chunk;
        chunk.add_op(OpCode::Return, chunk.final_line());
        if self.dump_code {
            println!("{chunk}")
        }

        Ok(())
    }

    fn statement(&mut self, stmt: &Stmt) -> Result<(), CarlaeError> {
        match stmt {
            Stmt::If(clause) => self.if_stmt(clause),
            Stmt::While(clause) => self.while_stmt(clause),
            Stmt::Print(cfg) => self.print_stmt(cfg),
            Stmt::Expression(expr) => self.expression_stmt(expr),
            Stmt::Variable(Assignment { name, initializer }) => {
                self.assignment_stmt(name, initializer)
            }
            Stmt::Function(f) => self.function_def(f),
            s => Err(CarlaeError::Compile(format!("Unknown statement {s}"))),
        }
    }

    fn if_stmt(&mut self, clause: &IfClause) -> Result<(), CarlaeError> {
        self.expression(&clause.cond)?;
        let jumpif_idx = self.jump(OpCode::JumpIfFalse(self.function.chunk.code.len() + 3))?;
        let line = self.function.chunk.final_line();
        self.function.chunk.add_op(OpCode::Pop, line);
        for stmt in &clause.then {
            self.statement(stmt)?;
        }

        let jump_idx = self.jump(OpCode::Jump(self.function.chunk.code.len() + 2))?;
        let chunk = &mut self.function.chunk;
        chunk.add_op(OpCode::Pop, chunk.final_line());
        chunk.code[jumpif_idx] = OpCode::JumpIfFalse(chunk.code.len() - 1);
        if let Some(else_stmts) = &clause.r#else {
            for stmt in else_stmts {
                self.statement(stmt)?;
            }
        }
        self.function.chunk.code[jump_idx] = OpCode::Jump(self.function.chunk.code.len());

        Ok(())
    }

    fn while_stmt(&mut self, clause: &WhileClause) -> Result<(), CarlaeError> {
        let cond_idx = self.function.chunk.code.len();
        self.expression(&clause.cond)?;
        let jumpif_idx = self.jump(OpCode::JumpIfFalse(self.function.chunk.code.len() + 2))?;
        let line = self.function.chunk.final_line();
        self.function.chunk.add_op(OpCode::Pop, line);

        for stmt in &clause.body {
            self.statement(stmt)?;
        }
        let chunk = &mut self.function.chunk;
        chunk.add_op(OpCode::Jump(cond_idx), chunk.final_line());
        chunk.code[jumpif_idx] = OpCode::JumpIfFalse(chunk.code.len());
        chunk.add_op(OpCode::Pop, chunk.final_line());

        Ok(())
    }

    fn jump(&mut self, op: OpCode) -> Result<usize, CarlaeError> {
        let chunk = &mut self.function.chunk;
        let line = chunk.final_line();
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

    fn print_stmt(&mut self, cfg: &PrintConfig) -> Result<(), CarlaeError> {
        for expr in &cfg.exprs {
            self.expression(expr)?;
        }
        let chunk = &mut self.function.chunk;
        let n = cfg.exprs.len();
        match cfg.mode {
            PrintMode::FinalNewline => chunk.add_op(OpCode::Println(n), cfg.keyword.line),
            PrintMode::NoNewline => chunk.add_op(OpCode::Print(n), cfg.keyword.line),
        }

        Ok(())
    }

    fn expression_stmt(&mut self, expr: &Expr) -> Result<(), CarlaeError> {
        self.expression(expr)?;
        let chunk = &mut self.function.chunk;
        chunk.add_op(OpCode::Pop, chunk.final_line());
        Ok(())
    }

    fn assignment_stmt(&mut self, name: &Token, initializer: &Expr) -> Result<(), CarlaeError> {
        self.expression(initializer)?;
        let chunk = &mut self.function.chunk;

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
                // Re-assignment
                let idx = self.locals.len() - (idx + 1);
                self.locals[idx] = local;
                idx
            } else {
                // Initial assignment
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

    fn function_def(&mut self, func_def: &FuncDef) -> Result<(), CarlaeError> {
        // TODO: Handle local func via self.locals.push
        let const_idx = self
            .function
            .chunk
            .add_constant(Value::String(Rc::new(func_def.name.lexeme.to_owned())));

        self.function_value(func_def)?;

        // TODO: Handle local func via SetLocal
        let chunk = &mut self.function.chunk;
        chunk.add_op(OpCode::SetGlobal(const_idx), chunk.final_line());
        Ok(())
    }

    fn function_value(&mut self, func_def: &FuncDef) -> Result<(), CarlaeError> {
        let mut compiler = Compiler::new(FunctionKind::Function, false);
        compiler.function.name = func_def.name.lexeme.to_owned();
        compiler.scope_depth += self.scope_depth + 1;

        for param in func_def.params.iter() {
            compiler.function.arity += 1;
            compiler.locals.push(Local {
                name: param.to_owned(),
                depth: compiler.scope_depth,
            });
        }

        // TODO: Handle return in body
        for stmt in func_def.body.iter() {
            compiler.statement(stmt)?;
        }

        let chunk = &mut compiler.function.chunk;
        chunk.add_op(OpCode::None, chunk.final_line());
        chunk.add_op(OpCode::Return, chunk.final_line());

        // Emitting constant into *parent* compiler's function
        let fval_idx = self
            .function
            .chunk
            .add_constant(Value::Function(Rc::new(compiler.function)));
        self.function
            .chunk
            .add_op(OpCode::Constant(fval_idx), func_def.name.line);
        Ok(())
    }

    fn expression(&mut self, expr: &Expr) -> Result<(), CarlaeError> {
        match expr {
            Expr::Literal { value, token } => self.literal(value, token),
            Expr::Unary { operator, right } => self.unary(operator, right),
            Expr::Binary {
                left,
                operator,
                right,
            } => self.binary(left, operator, right),
            Expr::Logical {
                left,
                operator,
                right,
            } => self.logical(left, operator, right),
            Expr::Grouping(expr) => self.expression(expr),
            Expr::Variable(token) => self.variable(token),
            Expr::Call {
                callee,
                args,
                paren,
            } => self.call(callee, args, paren),
            e => Err(CarlaeError::Compile(format!("Unknown expression {e}"))),
        }
    }

    fn unary(&mut self, operator: &Token, right: &Expr) -> Result<(), CarlaeError> {
        self.expression(right)?;
        let chunk = &mut self.function.chunk;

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

    fn binary(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<(), CarlaeError> {
        self.expression(left)?;
        self.expression(right)?;
        let chunk = &mut self.function.chunk;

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

    fn logical(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<(), CarlaeError> {
        self.expression(left)?;

        match &operator.kind {
            TokenKind::And => {
                let jump_idx =
                    self.jump(OpCode::JumpIfFalse(self.function.chunk.code.len() + 2))?;
                self.function.chunk.add_op(OpCode::Pop, operator.line);
                let res = self.expression(right);
                self.function.chunk.code[jump_idx] =
                    OpCode::JumpIfFalse(self.function.chunk.code.len());
                res
            }
            TokenKind::Or => {
                let jump_idx = self.jump(OpCode::JumpIfTrue(self.function.chunk.code.len() + 2))?;
                self.function.chunk.add_op(OpCode::Pop, operator.line);
                let res = self.expression(right);
                self.function.chunk.code[jump_idx] =
                    OpCode::JumpIfTrue(self.function.chunk.code.len());
                res
            }
            op => Err(CarlaeError::Compile(format!(
                "[Line {}]: Invalid logical operator {op:?}.",
                operator.line
            ))),
        }
    }

    fn literal(&mut self, val: &LiteralValue, token: &Token) -> Result<(), CarlaeError> {
        let chunk = &mut self.function.chunk;

        match val {
            LiteralValue::Number(n) => self.number(*n, token),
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
            LiteralValue::String(s) => self.string(s, token),
            v => Err(CarlaeError::Compile(format!(
                "[Line {}]: Unknown literal value {v}",
                token.line
            ))),
        }
    }

    fn number(&mut self, n: f64, token: &Token) -> Result<(), CarlaeError> {
        let chunk = &mut self.function.chunk;
        let idx = chunk.add_constant(Value::Number(n));
        chunk.add_op(OpCode::Constant(idx), token.line);
        Ok(())
    }

    fn string(&mut self, s: &str, token: &Token) -> Result<(), CarlaeError> {
        let chunk = &mut self.function.chunk;
        let idx = chunk.add_constant(Value::String(Rc::new(s.to_string())));
        chunk.add_op(OpCode::Constant(idx), token.line);
        Ok(())
    }

    fn variable(&mut self, token: &Token) -> Result<(), CarlaeError> {
        let chunk = &mut self.function.chunk;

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

    fn call(&mut self, callee: &Expr, args: &[Expr], paren: &Token) -> Result<(), CarlaeError> {
        self.expression(callee)?;
        for arg in args.iter() {
            self.expression(arg)?;
        }
        self.function
            .chunk
            .add_op(OpCode::Call(args.len()), paren.line);
        Ok(())
    }
}
