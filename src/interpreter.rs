use std::cell::RefCell;
use std::rc::Rc;

use crate::builtins::BuiltinFunction;
use crate::environment::Environment;
use crate::error::CarlaeError;
use crate::object::CarlaeObject;
use crate::stmt::Stmt;

pub struct Interpreter {
    pub globals: Rc<RefCell<Environment>>,
    pub env: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Rc::new(RefCell::new(Environment::new()));
        let env = globals.clone();

        let clock = CarlaeObject::Builtin(BuiltinFunction::Clock);
        globals.borrow_mut().bind(clock.to_string(), clock);

        Interpreter { globals, env }
    }

    pub fn interpret(&mut self, program: &[Stmt]) -> Result<(), CarlaeError> {
        for stmt in program.iter() {
            self.execute(stmt)?
                .continue_ok()
                .map_err(|e| CarlaeError::Runtime("return statement outside of function".into()))?
        }

        Ok(())
    }
}
