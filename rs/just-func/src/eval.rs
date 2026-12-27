//! Evaluation (spec/semantics.md §4, §5, §8, §9, §11).

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::ast::{Callee, Expr, FnDef, Program, TypeTag};
use crate::core;
use crate::data::{release, Data};
use crate::error::{fail, Error, ErrorKind, Res};
use crate::host::{HostFn, Limits};
use crate::number::norm;
use crate::value::{lookup, Closure, Env, EnvNode, Func, Str, Value};

pub(crate) struct Machine<'a> {
    pub(crate) limits: Limits,
    pub(crate) steps: u64,
    pub(crate) memory: u64,
    program: &'a Program,
    /// The values of the definitions of each module, by slot.
    globals: Vec<Vec<Value>>,
    /// Which `fn` expressions are being applied (§5.2).
    active: Vec<bool>,
    hosts: &'a [&'a HostFn],
}

fn push(env: Env, value: Value) -> Env {
    Some(Rc::new(EnvNode { value, next: env }))
}

// Errors are built away from the functions that recurse, which keeps the
// frames those leave on the native stack small.

#[cold]
#[inline(never)]
fn too_deep() -> Res<Value> {
    fail(
        ErrorKind::DepthLimitExceeded,
        "evaluation is nested deeper than the depth budget",
    )
}

#[cold]
#[inline(never)]
fn wrong_arity(takes: usize, given: usize) -> Res<Value> {
    fail(
        ErrorKind::ArityMismatch,
        format!("the function takes {takes} argument(s) and was given {given}"),
    )
}

#[cold]
#[inline(never)]
fn wrong_parameter_type(tag: TypeTag, argument: &Value) -> Res<Value> {
    fail(
        ErrorKind::TypeMismatch,
        format!(
            "a parameter of type {} was given a {}",
            tag.name(),
            argument.type_name()
        ),
    )
}

#[cold]
#[inline(never)]
fn recursion() -> Res<Value> {
    fail(
        ErrorKind::RecursionNotAllowed,
        "a function was applied while it was already being applied",
    )
}

#[cold]
#[inline(never)]
fn mismatch<T>(message: &str) -> Res<T> {
    fail(ErrorKind::TypeMismatch, message)
}

impl<'a> Machine<'a> {
    pub(crate) fn new(program: &'a Program, hosts: &'a [&'a HostFn], limits: Limits) -> Machine<'a> {
        Machine {
            limits,
            steps: 0,
            memory: 0,
            program,
            globals: program.modules.iter().map(|_| Vec::new()).collect(),
            active: vec![false; program.sites as usize],
            hosts,
        }
    }

    // ---- budgets (§9) ----

    pub(crate) fn step(&mut self, amount: u64) -> Res<()> {
        let total = self.steps.saturating_add(amount);
        if total > self.limits.steps {
            return fail(ErrorKind::StepLimitExceeded, "the run used more steps than its budget");
        }
        self.steps = total;
        Ok(())
    }

    pub(crate) fn mem(&mut self, amount: u64) -> Res<()> {
        let total = self.memory.saturating_add(amount);
        if total > self.limits.memory {
            return fail(
                ErrorKind::MemoryLimitExceeded,
                "the run allocated more memory than its budget",
            );
        }
        self.memory = total;
        Ok(())
    }

    fn nested(&self, value: Value) -> Res<Value> {
        if value.nesting() > self.limits.depth {
            return fail(
                ErrorKind::DepthLimitExceeded,
                "a value is nested deeper than the depth budget",
            );
        }
        Ok(value)
    }

    /// Builds a list; its charges have been made by the caller.
    pub(crate) fn make_list(&self, items: Vec<Value>) -> Res<Value> {
        self.nested(Value::list_unchecked(items))
    }

    /// Builds an object; its charges have been made by the caller.
    pub(crate) fn make_object(&self, entries: BTreeMap<Str, Value>) -> Res<Value> {
        self.nested(Value::object_unchecked(entries))
    }

    // ---- evaluation (§4) ----

    pub(crate) fn eval(&mut self, expr: &Expr, env: &Env, depth: u32) -> Res<Value> {
        if depth > self.limits.depth {
            return too_deep();
        }
        self.step(1)?;
        match expr {
            Expr::Const(value) => Ok(value.clone()),
            Expr::Local(index) => Ok(lookup(env, *index).clone()),
            Expr::Global(module, slot) => Ok(self.globals[*module as usize][*slot as usize].clone()),
            Expr::Object(members) => self.eval_object(members, env, depth),
            Expr::If(parts) => self.eval_if(parts, env, depth),
            Expr::Cond(clauses) => self.eval_cond(clauses, env, depth),
            Expr::And(parts) => self.eval_all(parts, true, env, depth),
            Expr::Or(parts) => self.eval_all(parts, false, env, depth),
            Expr::Let(values, body) => self.eval_let(values, body, env, depth),
            Expr::Do(parts) => self.eval_do(parts, env, depth),
            Expr::Fn(def) => self.eval_fn(def, env),
            Expr::Call(callee, arguments) => self.eval_call(callee, arguments, env, depth),
        }
    }

    // Each form has its own function, so that the frame `eval` leaves on the
    // native stack at every level of depth holds no more than one form needs.

    #[inline(never)]
    fn eval_if(&mut self, parts: &(Expr, Expr, Option<Expr>), env: &Env, depth: u32) -> Res<Value> {
        let (condition, then, otherwise) = parts;
        match self.eval(condition, env, depth + 1)? {
            Value::Bool(true) => self.eval(then, env, depth + 1),
            Value::Bool(false) => match otherwise {
                Some(otherwise) => self.eval(otherwise, env, depth + 1),
                None => Ok(Value::Null),
            },
            _ => mismatch("if: the condition must be a boolean"),
        }
    }

    #[inline(never)]
    fn eval_cond(&mut self, clauses: &[(Expr, Expr)], env: &Env, depth: u32) -> Res<Value> {
        for (test, result) in clauses {
            match self.eval(test, env, depth + 1)? {
                Value::Bool(true) => return self.eval(result, env, depth + 1),
                Value::Bool(false) => {}
                _ => return mismatch("cond: a condition must be a boolean"),
            }
        }
        Ok(Value::Null)
    }

    /// `and` (`unit` true) and `or` (`unit` false): the first operand that is
    /// not `unit` decides.
    #[inline(never)]
    fn eval_all(&mut self, parts: &[Expr], unit: bool, env: &Env, depth: u32) -> Res<Value> {
        for part in parts {
            match self.eval(part, env, depth + 1)? {
                Value::Bool(value) if value == unit => {}
                Value::Bool(value) => return Ok(Value::Bool(value)),
                _ if unit => return mismatch("and: every operand must be a boolean"),
                _ => return mismatch("or: every operand must be a boolean"),
            }
        }
        Ok(Value::Bool(unit))
    }

    #[inline(never)]
    fn eval_do(&mut self, parts: &[Expr], env: &Env, depth: u32) -> Res<Value> {
        let mut last = Value::Null;
        for part in parts {
            last = self.eval(part, env, depth + 1)?;
        }
        Ok(last)
    }

    #[inline(never)]
    fn eval_fn(&mut self, def: &Rc<FnDef>, env: &Env) -> Res<Value> {
        self.mem(1)?;
        Ok(Value::Func(Rc::new(Func::Closure(Closure {
            def: def.clone(),
            env: env.clone(),
        }))))
    }

    #[inline(never)]
    fn eval_object(&mut self, members: &[(Str, Expr)], env: &Env, depth: u32) -> Res<Value> {
        let mut entries = BTreeMap::new();
        for (key, expr) in members {
            let value = self.eval(expr, env, depth + 1)?;
            entries.insert(key.clone(), value);
        }
        self.mem(1 + entries.len() as u64)?;
        self.make_object(entries)
    }

    #[inline(never)]
    fn eval_let(&mut self, values: &[Expr], body: &Expr, env: &Env, depth: u32) -> Res<Value> {
        let mut scope = env.clone();
        for value in values {
            let value = self.eval(value, &scope, depth + 1)?;
            scope = push(scope, value);
        }
        self.eval(body, &scope, depth + 1)
    }

    #[inline(never)]
    fn eval_call(&mut self, callee: &Callee, arguments: &[Expr], env: &Env, depth: u32) -> Res<Value> {
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            values.push(self.eval(argument, env, depth + 1)?);
        }
        match callee {
            Callee::Core(function) => core::call(self, *function, values, depth),
            Callee::Host(host) => self.call_host(*host, values),
            Callee::Local(index) => {
                let function = lookup(env, *index).clone();
                self.apply_value(&function, values, depth)
            }
            Callee::Global(module, slot) => {
                let function = self.globals[*module as usize][*slot as usize].clone();
                self.apply_value(&function, values, depth)
            }
        }
    }

    // ---- application (§5) ----

    /// Applies a value. `depth` is that of the call expression doing so.
    pub(crate) fn apply_value(&mut self, function: &Value, arguments: Vec<Value>, depth: u32) -> Res<Value> {
        match function {
            Value::Func(function) => self.apply(function, arguments, depth),
            _ => fail(
                ErrorKind::NotCallable,
                "the name of a call is bound to a value that is not a function",
            ),
        }
    }

    pub(crate) fn apply(&mut self, function: &Rc<Func>, arguments: Vec<Value>, depth: u32) -> Res<Value> {
        match &**function {
            Func::Closure(closure) => self.apply_closure(closure, arguments, depth),
            Func::Core(function) => core::call(self, *function, arguments, depth),
            Func::Host(host) => self.call_host(*host, arguments),
        }
    }

    // §5.1
    fn apply_closure(&mut self, closure: &Closure, arguments: Vec<Value>, depth: u32) -> Res<Value> {
        let def = &closure.def;
        if arguments.len() != def.params.len() {
            return wrong_arity(def.params.len(), arguments.len());
        }
        for (tag, argument) in def.params.iter().zip(&arguments) {
            if let Some(tag) = tag {
                if !tag.accepts(argument) {
                    return wrong_parameter_type(*tag, argument);
                }
            }
        }
        let site = def.site as usize;
        if self.active[site] {
            return recursion();
        }
        let mut env = closure.env.clone();
        for argument in arguments {
            env = push(env, argument);
        }
        self.active[site] = true;
        let result = self.eval(&def.body, &env, depth + 1);
        self.active[site] = false;
        result
    }

    // §8
    fn call_host(&mut self, host: u32, arguments: Vec<Value>) -> Res<Value> {
        let host = self.hosts[host as usize];
        let mut data = Vec::with_capacity(arguments.len());
        let mut size = 0u64;
        for argument in &arguments {
            match argument.to_data() {
                Some((argument, argument_size)) => {
                    size = size.saturating_add(argument_size);
                    data.push(argument);
                }
                None => return mismatch("a function cannot be passed to a host function"),
            }
        }
        self.step(host.cost.saturating_add(size))?;
        let result = match (host.call)(&data) {
            Ok(result) => result,
            Err(_) => return fail(ErrorKind::HostFailure, format!("host function `{}` failed", host.name)),
        };
        let imported = self.import(&result);
        release(result);
        let (value, size) = imported?;
        self.mem(size)?;
        Ok(value)
    }

    /// Takes data from the host: a host function result or an argument to an
    /// export. Returns the value and its size (§2.6).
    pub(crate) fn import(&self, data: &Data) -> Res<(Value, u64)> {
        // First that it is data at all, without recursion: the host may hand
        // over something nested deeper than the native stack allows.
        let mut pending = vec![data];
        while let Some(item) = pending.pop() {
            match item {
                Data::Number(n) if !n.is_finite() => {
                    return fail(ErrorKind::HostFailure, "the host supplied a number that is not finite");
                }
                Data::List(items) => pending.extend(items.iter()),
                Data::Object(entries) => pending.extend(entries.values()),
                _ => {}
            }
        }
        self.import_within(data, 0)
    }

    fn import_within(&self, data: &Data, open: u32) -> Res<(Value, u64)> {
        let too_deep = || {
            fail(
                ErrorKind::DepthLimitExceeded,
                "a value from the host is nested deeper than the depth budget",
            )
        };
        Ok(match data {
            Data::Null => (Value::Null, 1),
            Data::Bool(b) => (Value::Bool(*b), 1),
            Data::Number(n) => (Value::Num(norm(*n)), 1),
            Data::String(s) => {
                let s = Str::new(s.clone());
                let size = 1 + s.len() as u64;
                (Value::Str(s), size)
            }
            Data::List(items) => {
                if open >= self.limits.depth {
                    return too_deep();
                }
                let mut size = 1u64;
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    let (value, item_size) = self.import_within(item, open + 1)?;
                    size = size.saturating_add(item_size);
                    values.push(value);
                }
                (Value::list_unchecked(values), size)
            }
            Data::Object(entries) => {
                if open >= self.limits.depth {
                    return too_deep();
                }
                let mut size = 1u64;
                let mut values = BTreeMap::new();
                for (key, value) in entries {
                    let key = Str::new(key.clone());
                    let (value, value_size) = self.import_within(value, open + 1)?;
                    size = size.saturating_add(key.len() as u64).saturating_add(value_size);
                    values.insert(key, value);
                }
                (Value::object_unchecked(values), size)
            }
        })
    }

    // ---- a run (§11) ----

    /// Steps 2 to 5 of §11. `call` is the export to call and its arguments;
    /// `None` evaluates the body.
    pub(crate) fn run(&mut self, call: Option<(&str, &[Data])>) -> Res<Data> {
        let program = self.program;
        let entry = &program.modules[program.entry as usize];

        let call = match call {
            None => None,
            Some((name, arguments)) => {
                let Some(slot) = entry.exports.get(name) else {
                    return fail(
                        ErrorKind::UnknownIdentifier,
                        "the entry document has no export of that name",
                    );
                };
                let mut values = Vec::with_capacity(arguments.len());
                let mut size = 0u64;
                for argument in arguments {
                    let (value, argument_size) = self.import(argument)?;
                    size = size.saturating_add(argument_size);
                    values.push(value);
                }
                self.mem(size)?;
                Some((*slot, values))
            }
        };

        for module in &program.order {
            for expr in &program.modules[*module as usize].defs {
                let value = self.eval(expr, &None, 1)?;
                self.globals[*module as usize].push(value);
            }
        }

        let value = match call {
            None => match &entry.body {
                Some(body) => self.eval(body, &None, 1)?,
                None => Value::Null,
            },
            Some((slot, arguments)) => {
                let function = self.globals[program.entry as usize][slot as usize].clone();
                match &function {
                    Value::Func(function) => self.apply(function, arguments, 0)?,
                    _ => return fail(ErrorKind::NotCallable, "the export is not a function"),
                }
            }
        };

        let Some((data, size)) = value.to_data() else {
            return Err(Error::new(
                ErrorKind::InvalidResult,
                "the result is, or contains, a function",
            ));
        };
        if size > self.limits.output {
            return fail(
                ErrorKind::OutputLimitExceeded,
                "the result is larger than the output budget",
            );
        }
        Ok(data)
    }
}
