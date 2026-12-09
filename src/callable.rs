use std::cell::RefCell;
use std::fmt::Debug;
use std::ops::ControlFlow;
use std::rc::Rc;

use crate::error::CarlaeError;
use crate::interpreter::Interpreter;
use crate::object::CarlaeObject;
use crate::stmt::FuncDef;

#[derive(Debug, PartialEq)]
pub struct CarlaeFunction {
    pub def: FuncDef,
}

impl CarlaeFunction {
    pub fn call(
        &self,
        args: Vec<CarlaeObject>,
        interpreter: &mut Interpreter,
    ) -> Result<CarlaeObject, CarlaeError> {
        let previous = interpreter.env.clone();
        let globals = interpreter.globals.borrow().clone();
        interpreter.env = Rc::new(RefCell::new(globals));

        for (param, arg) in self.def.params.iter().zip(args) {
            interpreter.env.borrow_mut().bind(param.lexeme.clone(), arg);
        }

        let res: ControlFlow<Result<CarlaeObject, CarlaeError>> = self
            .def
            .body
            .iter()
            .try_for_each(|stmt| match interpreter.execute(stmt) {
                Ok(ControlFlow::Break(obj)) => ControlFlow::Break(Ok(obj)),
                Ok(ControlFlow::Continue(_)) => ControlFlow::Continue(()),
                Err(e) => ControlFlow::Break(Err(e)),
            });

        interpreter.env = previous;

        match res {
            // Implicitly returning None if no return stmt
            ControlFlow::Continue(_) => Ok(CarlaeObject::None),
            ControlFlow::Break(Ok(obj)) => Ok(obj),
            ControlFlow::Break(Err(e)) => Err(e),
        }
    }

    pub fn arity(&self) -> usize {
        self.def.params.len()
    }

    pub fn name(&self) -> &str {
        &self.def.name.lexeme
    }
}
