use std::collections::HashMap;
use std::rc::Rc;

use crate::chunk::{Chunk, OpCode};
use crate::error::CarlaeError;
use crate::value::{self, CarlaeFunction, Value};

pub struct Vm {
    frames: Vec<CallFrame>,
    stack: Vec<Value>,
    globals: HashMap<Rc<String>, Value>,
    debug_trace: bool,
}

impl Vm {
    pub fn new(function: CarlaeFunction, debug_trace: bool) -> Self {
        let frame = CallFrame {
            function: Rc::new(function),
            ip: 0,
            slot: 0,
        };
        Vm {
            frames: vec![frame],
            stack: Vec::new(),
            globals: HashMap::new(),
            debug_trace,
        }
    }

    fn read_frame(&self) -> &CallFrame {
        self.frames.last().expect("Call frame present")
    }

    fn mut_frame(&mut self) -> &mut CallFrame {
        self.frames.last_mut().expect("Call frame present")
    }

    fn read_constant(&self, index: usize) -> &Value {
        &self.read_frame().function.chunk.constants[index]
    }

    fn prev_line(&self) -> usize {
        let frame = self.read_frame();
        frame.function.chunk.lines[frame.ip - 1]
    }

    pub fn run(&mut self) -> Result<(), CarlaeError> {
        while !self.frames.is_empty() {
            let frame = self.mut_frame();
            let instruction = frame.read_op();

            if self.debug_trace {
                self.stack_trace(&instruction);
                println!("{instruction}");
            }

            match instruction {
                OpCode::Constant(c) => {
                    let val = self.read_constant(c);
                    self.stack.push(val.clone());
                }
                OpCode::True => self.stack.push(Value::Boolean(true)),
                OpCode::False => self.stack.push(Value::Boolean(false)),
                OpCode::None => self.stack.push(Value::None),
                OpCode::Negate => {
                    if let Some(val) = self.stack.pop() {
                        self.stack.push(Value::Number(-val.as_number()?))
                    } else {
                        return Err(CarlaeError::Runtime(format!(
                            "[Line {}]: Missing operand for `-`",
                            self.prev_line()
                        )));
                    }
                }
                OpCode::Not => {
                    if let Some(val) = self.stack.pop() {
                        self.stack.push(Value::Boolean(!val.is_truthy()))
                    } else {
                        return Err(CarlaeError::Runtime(format!(
                            "[Line {}]: Missing operand for `not`",
                            self.prev_line()
                        )));
                    }
                }
                op @ (OpCode::Add
                | OpCode::Subtract
                | OpCode::Multiply
                | OpCode::Divide
                | OpCode::Equal
                | OpCode::Greater
                | OpCode::Less) => self.binary_op(&op)?,
                op @ (OpCode::Print(n) | OpCode::Println(n)) => {
                    let first_arg = self
                        .stack
                        .len()
                        .checked_sub(n)
                        .expect("All values to print present in stack.");
                    self.print_op(&op, first_arg)?
                }
                OpCode::SetGlobal(c) => self.set_global(c)?,
                OpCode::GetGlobal(c) => self.get_global(c)?,
                OpCode::SetLocal(i) => self.set_local(i)?,
                OpCode::GetLocal(i) => self.get_local(i)?,
                OpCode::JumpIfFalse(i) => self.jump(i, false)?,
                OpCode::JumpIfTrue(i) => self.jump(i, true)?,
                OpCode::Jump(i) => self.mut_frame().ip = i,
                OpCode::Call(n) => self.call(n)?,
                OpCode::Pop => _ = self.stack.pop(),
                OpCode::Return => return Ok(()),
                op => return Err(CarlaeError::Runtime(format!("Unknown opcode: {op}"))),
            }
        }

        Ok(())
    }

    pub fn stack_trace(&self, instruction: &OpCode) {
        print!("    ");
        if self.stack.is_empty() {
            println!("[ ]");
            return;
        }
        for val in self.stack.iter() {
            print!("[ {val} ]");
        }
        println!();
    }

    fn binary_op(&mut self, instruction: &OpCode) -> Result<(), CarlaeError> {
        let right = if let Some(val) = self.stack.pop() {
            val
        } else {
            return Err(CarlaeError::Runtime(format!(
                "[Line {}]: Missing right operand for binary operator",
                self.prev_line()
            )));
        };
        let left = if let Some(val) = self.stack.pop() {
            val
        } else {
            return Err(CarlaeError::Runtime(format!(
                "[Line {}]: Missing right operand for binary operator",
                self.prev_line()
            )));
        };

        let res = match instruction {
            OpCode::Add => match (left, right) {
                (
                    x @ (Value::Number(_) | Value::Boolean(_)),
                    y @ (Value::Number(_) | Value::Boolean(_)),
                ) => Value::Number(x.as_number()? + y.as_number()?),
                (Value::String(s), Value::String(t)) => Value::String(Rc::new(format!("{s}{t}"))),
                (x, y) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid arguments to binary operator +: {x}, {y}",
                        self.prev_line()
                    )));
                }
            },
            OpCode::Subtract => match (left, right) {
                (
                    x @ (Value::Number(_) | Value::Boolean(_)),
                    y @ (Value::Number(_) | Value::Boolean(_)),
                ) => Value::Number(x.as_number()? - y.as_number()?),
                (x, y) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid arguments to binary operator -: {x}, {y}",
                        self.prev_line()
                    )));
                }
            },
            OpCode::Multiply => match (left, right) {
                (
                    x @ (Value::Number(_) | Value::Boolean(_)),
                    y @ (Value::Number(_) | Value::Boolean(_)),
                ) => Value::Number(x.as_number()? * y.as_number()?),
                (Value::Number(n), Value::String(s)) | (Value::String(s), Value::Number(n)) => {
                    if n.fract() == 0.0 {
                        Value::String(Rc::new(s.repeat(n as usize)))
                    } else {
                        return Err(CarlaeError::Runtime(format!(
                            "[Line {}]: Can't multiply strings by fractional numbers",
                            self.prev_line()
                        )));
                    }
                }
                (x, y) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid arguments to binary operator *: {x}, {y}",
                        self.prev_line()
                    )));
                }
            },
            OpCode::Divide => match (left, right) {
                (
                    x @ (Value::Number(_) | Value::Boolean(_)),
                    y @ (Value::Number(_) | Value::Boolean(_)),
                ) => {
                    let y = y.as_number()?;
                    if y == 0.0 {
                        return Err(CarlaeError::Runtime(format!(
                            "[Line {}]: Cannot divide by zero",
                            self.prev_line()
                        )));
                    }
                    Value::Number(x.as_number()? / y)
                }
                (x, y) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid arguments to binary operator /: {x}, {y}",
                        self.prev_line()
                    )));
                }
            },
            OpCode::Equal => match (left, right) {
                (Value::None, Value::None) => Value::Boolean(true),
                (Value::None, _) | (_, Value::None) => Value::Boolean(false),
                (Value::String(s), Value::String(t)) => Value::Boolean(s == t),
                (x, y) => Value::Boolean(x.as_number()? == y.as_number()?),
            },
            OpCode::Greater => match (left, right) {
                (Value::None, _) | (_, Value::None) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid argument to binary operator >: None",
                        self.prev_line()
                    )));
                }
                (Value::String(s), Value::String(t)) => Value::Boolean(s > t),
                (x, y) => Value::Boolean(x.as_number()? > y.as_number()?),
            },
            OpCode::Less => match (left, right) {
                (Value::None, _) | (_, Value::None) => {
                    return Err(CarlaeError::Runtime(format!(
                        "[Line {}]: Invalid argument to binary operator <: None",
                        self.prev_line()
                    )));
                }
                (Value::String(s), Value::String(t)) => Value::Boolean(s < t),
                (x, y) => Value::Boolean(x.as_number()? < y.as_number()?),
            },
            op => {
                return Err(CarlaeError::Runtime(format!(
                    "[Line {}]: Invalid binary operator {op}",
                    self.prev_line()
                )));
            }
        };
        self.stack.push(res);

        Ok(())
    }

    fn print_op(&mut self, op: &OpCode, start_idx: usize) -> Result<(), CarlaeError> {
        for i in start_idx..self.stack.len() {
            let val = self
                .stack
                .get(i)
                .expect("Value to print present in stack at given index");
            if i != start_idx {
                print!(" ");
            }
            print!("{val}");
        }
        self.stack.truncate(start_idx);
        if matches!(op, OpCode::Println(_)) {
            println!();
        }

        Ok(())
    }

    fn set_global(&mut self, index: usize) -> Result<(), CarlaeError> {
        let name = match self.read_constant(index) {
            Value::String(s) => s.clone(),
            _ => {
                return Err(CarlaeError::Runtime(format!(
                    "[Line {}]: Invalid name for variable assignment",
                    self.prev_line()
                )));
            }
        };
        let value = if let Some(val) = self.stack.pop() {
            val
        } else {
            return Err(CarlaeError::Runtime(format!(
                "[Line {}]: Missing value for variable assignment",
                self.prev_line()
            )));
        };
        self.globals.insert(name, value);
        Ok(())
    }

    fn get_global(&mut self, index: usize) -> Result<(), CarlaeError> {
        let name = match self.read_constant(index) {
            Value::String(s) => s,
            _ => {
                return Err(CarlaeError::Runtime(format!(
                    "[Line {}]: Invalid name for variable assignment",
                    self.prev_line()
                )));
            }
        };
        match self.globals.get(name) {
            Some(v) => self.stack.push(v.clone()),
            None => {
                return Err(CarlaeError::Runtime(format!(
                    "[Line {}]: Variable `{name}` does not exist",
                    self.prev_line()
                )));
            }
        };
        Ok(())
    }

    fn set_local(&mut self, index: usize) -> Result<(), CarlaeError> {
        if let Some(val) = self.stack.pop() {
            let slot = self.read_frame().slot;
            self.stack[slot + index] = val;
            Ok(())
        } else {
            Err(CarlaeError::Runtime(format!(
                "[Line {}]: Missing variable for variable assignment",
                self.prev_line()
            )))
        }
    }

    // TODO: Handle local not present by trying global lookup
    fn get_local(&mut self, index: usize) -> Result<(), CarlaeError> {
        let slot = self.read_frame().slot;
        if let Some(val) = self.stack.get(slot + index) {
            self.stack.push(val.clone());
            Ok(())
        } else {
            Err(CarlaeError::Runtime(format!(
                "[Line {}]: Variable does not exist at stack index {index}",
                self.prev_line()
            )))
        }
    }

    fn jump(&mut self, to: usize, r#if: bool) -> Result<(), CarlaeError> {
        let val = self
            .stack
            .last()
            .expect("Value from if condition on top of stack");
        if ((r#if && val.is_truthy()) || (!r#if && val.is_falsey())) {
            self.mut_frame().ip = to;
        }
        Ok(())
    }

    fn call(&mut self, n_args: usize) -> Result<(), CarlaeError> {
        let callee_idx = self.stack.len() - n_args - 1;
        let callee = self
            .stack
            .get(callee_idx)
            .expect("Callee on stack for funciton call");
        let func = match callee {
            Value::Function(f) => f,
            x => {
                return Err(CarlaeError::Evaluation(format!(
                    "[Line {}]: `{x}` is not callable",
                    self.prev_line()
                )));
            }
        };

        if n_args != func.arity {
            return Err(CarlaeError::Runtime(format!(
                "[Line {}]: Function {} expects {} args but received {n_args}",
                self.prev_line(),
                func.name,
                func.arity
            )));
        };

        let frame = CallFrame {
            function: func.clone(),
            ip: 0,
            slot: callee_idx,
        };
        self.frames.push(frame);
        Ok(())
    }
}

struct CallFrame {
    function: Rc<CarlaeFunction>,
    ip: usize,
    slot: usize,
}

impl CallFrame {
    fn read_op(&mut self) -> OpCode {
        let op = self.function.chunk.code[self.ip];
        self.ip += 1;
        op
    }
}
