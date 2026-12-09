use std::ops::ControlFlow;
use std::rc::Rc;

use crate::callable::CarlaeFunction;
use crate::error::CarlaeError;
use crate::interpreter::Interpreter;
use crate::object::CarlaeObject;
use crate::stmt::{
    Assignment, FuncDef, IfClause, PrintConfig, PrintMode, ReturnValue, Stmt, WhileClause,
};

impl Interpreter {
    pub fn execute(&mut self, stmt: &Stmt) -> Result<ControlFlow<CarlaeObject>, CarlaeError> {
        match stmt {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(ControlFlow::Continue(()))
            }
            Stmt::Function(f @ FuncDef { name, .. }) => {
                let func = Rc::new(CarlaeFunction { def: f.clone() });
                self.env
                    .borrow_mut()
                    .bind(name.lexeme.clone(), CarlaeObject::Function(func));
                Ok(ControlFlow::Continue(()))
            }
            Stmt::If(IfClause { cond, then, r#else }) => {
                if self.evaluate(cond)?.is_truthy() {
                    for stmt in then.iter() {
                        if let ControlFlow::Break(obj) = self.execute(stmt)? {
                            return Ok(ControlFlow::Break(obj));
                        }
                    }
                } else if let Some(else_stmts) = r#else {
                    for stmt in else_stmts.iter() {
                        if let ControlFlow::Break(obj) = self.execute(stmt)? {
                            return Ok(ControlFlow::Break(obj));
                        }
                    }
                }
                Ok(ControlFlow::Continue(()))
            }
            Stmt::While(WhileClause { cond, body }) => {
                while self.evaluate(cond)?.is_truthy() {
                    for stmt in body.iter() {
                        if let ControlFlow::Break(obj) = self.execute(stmt)? {
                            return Ok(ControlFlow::Break(obj));
                        }
                    }
                }
                Ok(ControlFlow::Continue(()))
            }
            Stmt::Print(PrintConfig {
                keyword,
                exprs,
                mode,
            }) => {
                let vals = exprs
                    .iter()
                    .map(|e| self.evaluate(e))
                    .collect::<Result<Vec<CarlaeObject>, CarlaeError>>()?;
                if let Some(e) = vals.first() {
                    print!("{e}")
                }
                for e in vals.iter().skip(1) {
                    print!(" {e}")
                }
                if matches!(mode, PrintMode::FinalNewline) {
                    println!();
                }
                Ok(ControlFlow::Continue(()))
            }
            Stmt::Return(ReturnValue { value, .. }) => {
                let ret = if let Some(expr) = value {
                    self.evaluate(expr)?
                } else {
                    CarlaeObject::None
                };

                Ok(ControlFlow::Break(ret))
            }
            Stmt::Variable(Assignment { name, initializer }) => {
                let value = self.evaluate(initializer)?;
                self.env.borrow_mut().bind(name.lexeme.to_string(), value);
                Ok(ControlFlow::Continue(()))
            }
        }
    }
}
