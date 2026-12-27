//! The core library: the 43 pure functions of spec/semantics.md §7, with the
//! steps and memory each one charges.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::error::{fail, Error, ErrorKind, Res};
use crate::eval::Machine;
use crate::number::{format_number, is_integer, norm, parse_number};
use crate::value::{Func, ListVal, ObjVal, Str, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CoreFn {
    Add,
    Sub,
    Mul,
    Div,
    IntDiv,
    Mod,
    Rem,
    Abs,
    Floor,
    Ceil,
    Round,
    Trunc,
    Min,
    Max,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Not,
    Str,
    Split,
    Join,
    Contains,
    ToNumber,
    Length,
    Slice,
    Get,
    TypeOf,
    List,
    Concat,
    Range,
    Reverse,
    Map,
    Filter,
    Reduce,
    Has,
    Keys,
    Values,
    Assoc,
    Dissoc,
    Merge,
}

const MANY: usize = usize::MAX;

/// Name, function, least and most arguments.
const TABLE: [(&str, CoreFn, usize, usize); 43] = [
    ("+", CoreFn::Add, 0, MANY),
    ("-", CoreFn::Sub, 1, MANY),
    ("*", CoreFn::Mul, 0, MANY),
    ("/", CoreFn::Div, 2, MANY),
    ("div", CoreFn::IntDiv, 2, 2),
    ("mod", CoreFn::Mod, 2, 2),
    ("rem", CoreFn::Rem, 2, 2),
    ("abs", CoreFn::Abs, 1, 1),
    ("floor", CoreFn::Floor, 1, 1),
    ("ceil", CoreFn::Ceil, 1, 1),
    ("round", CoreFn::Round, 1, 1),
    ("trunc", CoreFn::Trunc, 1, 1),
    ("min", CoreFn::Min, 1, MANY),
    ("max", CoreFn::Max, 1, MANY),
    ("==", CoreFn::Eq, 2, MANY),
    ("!=", CoreFn::Ne, 2, 2),
    ("<", CoreFn::Lt, 2, MANY),
    ("<=", CoreFn::Le, 2, MANY),
    (">", CoreFn::Gt, 2, MANY),
    (">=", CoreFn::Ge, 2, MANY),
    ("not", CoreFn::Not, 1, 1),
    ("str", CoreFn::Str, 0, MANY),
    ("split", CoreFn::Split, 2, 2),
    ("join", CoreFn::Join, 2, 2),
    ("contains", CoreFn::Contains, 2, 2),
    ("to-number", CoreFn::ToNumber, 1, 1),
    ("length", CoreFn::Length, 1, 1),
    ("slice", CoreFn::Slice, 2, 3),
    ("get", CoreFn::Get, 2, 3),
    ("type-of", CoreFn::TypeOf, 1, 1),
    ("list", CoreFn::List, 0, MANY),
    ("concat", CoreFn::Concat, 0, MANY),
    ("range", CoreFn::Range, 1, 3),
    ("reverse", CoreFn::Reverse, 1, 1),
    ("map", CoreFn::Map, 2, 2),
    ("filter", CoreFn::Filter, 2, 2),
    ("reduce", CoreFn::Reduce, 3, 3),
    ("has", CoreFn::Has, 2, 2),
    ("keys", CoreFn::Keys, 1, 1),
    ("values", CoreFn::Values, 1, 1),
    ("assoc", CoreFn::Assoc, 3, 3),
    ("dissoc", CoreFn::Dissoc, 2, 2),
    ("merge", CoreFn::Merge, 0, MANY),
];

impl CoreFn {
    pub(crate) fn from_name(name: &str) -> Option<CoreFn> {
        TABLE
            .iter()
            .find(|(candidate, ..)| *candidate == name)
            .map(|(_, function, ..)| *function)
    }

    /// `TABLE` is in the order of the enum.
    fn entry(self) -> &'static (&'static str, CoreFn, usize, usize) {
        &TABLE[self as usize]
    }

    pub(crate) fn name(self) -> &'static str {
        self.entry().0
    }
}

/// The names of the core functions, for documentation and tests.
pub fn core_function_names() -> Vec<&'static str> {
    TABLE.iter().map(|(name, ..)| *name).collect()
}

// ---- argument checks ----

fn wrong_type(function: CoreFn, expected: &str, got: &Value) -> Error {
    Error::new(
        ErrorKind::TypeMismatch,
        format!("{}: expected {}, got a {}", function.name(), expected, got.type_name()),
    )
}

fn number(function: CoreFn, value: &Value) -> Res<f64> {
    match value {
        Value::Num(n) => Ok(*n),
        other => Err(wrong_type(function, "a number", other)),
    }
}

fn integer(function: CoreFn, value: &Value) -> Res<i64> {
    match value {
        Value::Num(n) if is_integer(*n) => Ok(*n as i64),
        other => Err(wrong_type(function, "an integer", other)),
    }
}

fn string(function: CoreFn, value: &Value) -> Res<&Str> {
    match value {
        Value::Str(s) => Ok(s),
        other => Err(wrong_type(function, "a string", other)),
    }
}

fn list(function: CoreFn, value: &Value) -> Res<&Rc<ListVal>> {
    match value {
        Value::List(list) => Ok(list),
        other => Err(wrong_type(function, "a list", other)),
    }
}

fn object(function: CoreFn, value: &Value) -> Res<&Rc<ObjVal>> {
    match value {
        Value::Obj(object) => Ok(object),
        other => Err(wrong_type(function, "an object", other)),
    }
}

fn callable(function: CoreFn, value: &Value) -> Res<&Rc<Func>> {
    match value {
        Value::Func(f) => Ok(f),
        other => Err(wrong_type(function, "a function", other)),
    }
}

fn finite(function: CoreFn, x: f64) -> Res<f64> {
    if x.is_finite() {
        Ok(norm(x))
    } else {
        fail(
            ErrorKind::NumberOutOfRange,
            format!("{}: the result is not a finite number", function.name()),
        )
    }
}

fn zero_divisor<T>(function: CoreFn) -> Res<T> {
    fail(
        ErrorKind::DivisionByZero,
        format!("{}: the divisor is 0", function.name()),
    )
}

fn bad_argument<T>(function: CoreFn, message: &str) -> Res<T> {
    fail(ErrorKind::InvalidArgument, format!("{}: {}", function.name(), message))
}

fn num(x: f64) -> Value {
    Value::Num(norm(x))
}

// ---- equality (§2.5) ----

/// Recursion is bounded by the nesting of values, itself bounded by the depth budget.
pub(crate) fn equal(m: &mut Machine<'_>, a: &Value, b: &Value) -> Res<bool> {
    m.step(1)?;
    if matches!(a, Value::Func(_)) || matches!(b, Value::Func(_)) {
        return fail(ErrorKind::TypeMismatch, "functions cannot be compared");
    }
    Ok(match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => {
            if x.len() != y.len() {
                false
            } else {
                m.step(x.len() as u64)?;
                x.as_str() == y.as_str()
            }
        }
        (Value::List(x), Value::List(y)) => {
            if x.items.len() != y.items.len() {
                false
            } else {
                for (p, q) in x.items.iter().zip(&y.items) {
                    if !equal(m, p, q)? {
                        return Ok(false);
                    }
                }
                true
            }
        }
        (Value::Obj(x), Value::Obj(y)) => {
            if x.entries.len() != y.entries.len() {
                false
            } else {
                m.step(x.key_chars)?;
                if !x.entries.keys().eq(y.entries.keys()) {
                    false
                } else {
                    for (p, q) in x.entries.values().zip(y.entries.values()) {
                        if !equal(m, p, q)? {
                            return Ok(false);
                        }
                    }
                    true
                }
            }
        }
        _ => false,
    })
}

// ---- the functions (§7) ----

/// Applies a core function. `depth` is that of the call expression, used when
/// the function applies a closure in turn.
///
/// This function and the three it calls for `map`, `filter` and `reduce` stay
/// on the native stack while a closure runs, so they are kept small; the bulk
/// of the library is in `compute`, which never applies anything.
pub(crate) fn call(m: &mut Machine<'_>, function: CoreFn, args: Vec<Value>, depth: u32) -> Res<Value> {
    let (_, _, least, most) = *function.entry();
    if args.len() < least || args.len() > most {
        return wrong_arity(function, args.len());
    }
    match function {
        CoreFn::Map => map(m, &args, depth),
        CoreFn::Filter => filter(m, &args, depth),
        CoreFn::Reduce => reduce(m, &args, depth),
        _ => compute(m, function, args),
    }
}

#[cold]
#[inline(never)]
fn wrong_arity(function: CoreFn, given: usize) -> Res<Value> {
    fail(
        ErrorKind::ArityMismatch,
        format!("{}: wrong number of arguments ({given})", function.name()),
    )
}

#[inline(never)]
fn map(m: &mut Machine<'_>, args: &[Value], depth: u32) -> Res<Value> {
    let function = callable(CoreFn::Map, &args[0])?;
    let items = list(CoreFn::Map, &args[1])?;
    let count = items.items.len() as u64;
    m.step(count)?;
    m.mem(1 + count)?;
    let mut out = Vec::with_capacity(items.items.len());
    for item in &items.items {
        out.push(m.apply(function, vec![item.clone()], depth)?);
    }
    m.make_list(out)
}

#[inline(never)]
fn filter(m: &mut Machine<'_>, args: &[Value], depth: u32) -> Res<Value> {
    let function = callable(CoreFn::Filter, &args[0])?;
    let items = list(CoreFn::Filter, &args[1])?;
    m.step(items.items.len() as u64)?;
    let mut out = Vec::new();
    for item in &items.items {
        match m.apply(function, vec![item.clone()], depth)? {
            Value::Bool(true) => out.push(item.clone()),
            Value::Bool(false) => {}
            other => return Err(wrong_type(CoreFn::Filter, "a boolean from the function", &other)),
        }
    }
    m.mem(1 + out.len() as u64)?;
    m.make_list(out)
}

#[inline(never)]
fn reduce(m: &mut Machine<'_>, args: &[Value], depth: u32) -> Res<Value> {
    let function = callable(CoreFn::Reduce, &args[0])?;
    let items = list(CoreFn::Reduce, &args[2])?;
    m.step(items.items.len() as u64)?;
    let mut acc = args[1].clone();
    for item in &items.items {
        acc = m.apply(function, vec![acc, item.clone()], depth)?;
    }
    Ok(acc)
}

/// Every core function that applies no function. Arity is already checked.
#[inline(never)]
fn compute(m: &mut Machine<'_>, function: CoreFn, args: Vec<Value>) -> Res<Value> {
    let f = function;
    match f {
        CoreFn::Add => {
            for arg in &args {
                number(f, arg)?;
            }
            let mut acc = 0.0;
            for arg in &args {
                acc = finite(f, acc + number(f, arg)?)?;
            }
            Ok(num(acc))
        }
        CoreFn::Sub => {
            for arg in &args {
                number(f, arg)?;
            }
            let first = number(f, &args[0])?;
            if args.len() == 1 {
                return Ok(num(-first));
            }
            let mut acc = first;
            for arg in &args[1..] {
                acc = finite(f, acc - number(f, arg)?)?;
            }
            Ok(num(acc))
        }
        CoreFn::Mul => {
            for arg in &args {
                number(f, arg)?;
            }
            let mut acc = 1.0;
            for arg in &args {
                acc = finite(f, acc * number(f, arg)?)?;
            }
            Ok(num(acc))
        }
        CoreFn::Div => {
            for arg in &args {
                number(f, arg)?;
            }
            let mut acc = number(f, &args[0])?;
            for arg in &args[1..] {
                let divisor = number(f, arg)?;
                if divisor == 0.0 {
                    return zero_divisor(f);
                }
                acc = finite(f, acc / divisor)?;
            }
            Ok(num(acc))
        }
        CoreFn::IntDiv | CoreFn::Mod | CoreFn::Rem => {
            let a = integer(f, &args[0])?;
            let b = integer(f, &args[1])?;
            if b == 0 {
                return zero_divisor(f);
            }
            // i64 `/` and `%` truncate; adjust when the signs differ.
            let quotient = a / b;
            let remainder = a % b;
            let adjust = remainder != 0 && ((remainder < 0) != (b < 0));
            let result = match f {
                CoreFn::IntDiv => {
                    if adjust {
                        quotient - 1
                    } else {
                        quotient
                    }
                }
                CoreFn::Mod => {
                    if adjust {
                        remainder + b
                    } else {
                        remainder
                    }
                }
                _ => remainder,
            };
            Ok(num(result as f64))
        }
        CoreFn::Abs => Ok(num(number(f, &args[0])?.abs())),
        CoreFn::Floor => Ok(num(number(f, &args[0])?.floor())),
        CoreFn::Ceil => Ok(num(number(f, &args[0])?.ceil())),
        // `f64::round` rounds half away from zero, as §7.1 requires.
        CoreFn::Round => Ok(num(number(f, &args[0])?.round())),
        CoreFn::Trunc => Ok(num(number(f, &args[0])?.trunc())),
        CoreFn::Min | CoreFn::Max => {
            for arg in &args {
                number(f, arg)?;
            }
            let mut acc = number(f, &args[0])?;
            for arg in &args[1..] {
                let x = number(f, arg)?;
                if (f == CoreFn::Min && x < acc) || (f == CoreFn::Max && x > acc) {
                    acc = x;
                }
            }
            Ok(num(acc))
        }
        CoreFn::Eq => {
            for pair in args.windows(2) {
                if !equal(m, &pair[0], &pair[1])? {
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }
        CoreFn::Ne => Ok(Value::Bool(!equal(m, &args[0], &args[1])?)),
        CoreFn::Lt | CoreFn::Le | CoreFn::Gt | CoreFn::Ge => ordering(m, f, &args),
        CoreFn::Not => match &args[0] {
            Value::Bool(b) => Ok(Value::Bool(!b)),
            other => Err(wrong_type(f, "a boolean", other)),
        },
        CoreFn::Str => {
            let mut pieces: Vec<Cow<'_, str>> = Vec::with_capacity(args.len());
            let mut length = 0u64;
            for arg in &args {
                match arg {
                    Value::Str(s) => {
                        length = length.saturating_add(s.len() as u64);
                        pieces.push(Cow::Borrowed(s.as_str()));
                    }
                    Value::Num(n) => {
                        // Number text is ASCII: bytes are code points.
                        let text = format_number(*n);
                        length = length.saturating_add(text.len() as u64);
                        pieces.push(Cow::Owned(text));
                    }
                    Value::Bool(b) => {
                        let text = if *b { "true" } else { "false" };
                        length = length.saturating_add(text.len() as u64);
                        pieces.push(Cow::Borrowed(text));
                    }
                    other => return Err(wrong_type(f, "a string, a number or a boolean", other)),
                }
            }
            m.step(length)?;
            m.mem(1 + length)?;
            let mut out = String::new();
            for piece in &pieces {
                out.push_str(piece);
            }
            Ok(Value::Str(Str::with_len(out, length as usize)))
        }
        CoreFn::Split => {
            let s = string(f, &args[0])?;
            let separator = string(f, &args[1])?;
            if separator.len() == 0 {
                return bad_argument(f, "the separator is empty");
            }
            m.step(s.len() as u64 + separator.len() as u64)?;
            let pieces: Vec<Str> = s
                .as_str()
                .split(separator.as_str())
                .map(|piece| Str::new(piece.to_string()))
                .collect();
            let mut memory = 1 + pieces.len() as u64;
            for piece in &pieces {
                memory = memory.saturating_add(1 + piece.len() as u64);
            }
            m.mem(memory)?;
            m.make_list(pieces.into_iter().map(Value::Str).collect())
        }
        CoreFn::Join => {
            let items = list(f, &args[0])?;
            let separator = string(f, &args[1])?;
            let mut length = 0u64;
            for item in &items.items {
                length = length.saturating_add(string(f, item)?.len() as u64);
            }
            let gaps = items.items.len().saturating_sub(1) as u64;
            length = length.saturating_add(gaps.saturating_mul(separator.len() as u64));
            m.step((items.items.len() as u64).saturating_add(length))?;
            m.mem(1u64.saturating_add(length))?;
            let mut out = String::new();
            for (i, item) in items.items.iter().enumerate() {
                if i > 0 {
                    out.push_str(separator.as_str());
                }
                out.push_str(string(f, item)?.as_str());
            }
            Ok(Value::Str(Str::with_len(out, length as usize)))
        }
        CoreFn::Contains => {
            let s = string(f, &args[0])?;
            let sub = string(f, &args[1])?;
            m.step(s.len() as u64 + sub.len() as u64)?;
            Ok(Value::Bool(s.as_str().contains(sub.as_str())))
        }
        CoreFn::ToNumber => {
            let s = string(f, &args[0])?;
            m.step(s.len() as u64)?;
            Ok(match parse_number(s.as_str()) {
                Some(n) => Value::Num(n),
                None => Value::Null,
            })
        }
        CoreFn::Length => match &args[0] {
            Value::Str(s) => Ok(num(s.len() as f64)),
            Value::List(items) => Ok(num(items.items.len() as f64)),
            Value::Obj(entries) => Ok(num(entries.entries.len() as f64)),
            other => Err(wrong_type(f, "a string, a list or an object", other)),
        },
        CoreFn::Slice => slice(m, f, &args),
        CoreFn::Get => {
            let fallback = || args.get(2).cloned().unwrap_or(Value::Null);
            match &args[0] {
                Value::List(items) => {
                    let index = integer(f, &args[1])?;
                    Ok(match usize::try_from(index).ok().and_then(|i| items.items.get(i)) {
                        Some(item) => item.clone(),
                        None => fallback(),
                    })
                }
                Value::Obj(entries) => {
                    let key = string(f, &args[1])?;
                    m.step(key.len() as u64)?;
                    Ok(match entries.entries.get(key.as_str()) {
                        Some(value) => value.clone(),
                        None => fallback(),
                    })
                }
                other => Err(wrong_type(f, "a list or an object", other)),
            }
        }
        CoreFn::TypeOf => Ok(Value::str(args[0].type_name())),
        CoreFn::List => {
            m.mem(1 + args.len() as u64)?;
            m.make_list(args)
        }
        CoreFn::Concat => {
            let mut total = 0u64;
            for arg in &args {
                total = total.saturating_add(list(f, arg)?.items.len() as u64);
            }
            m.step(total)?;
            m.mem(1u64.saturating_add(total))?;
            let mut out = Vec::with_capacity(total as usize);
            for arg in &args {
                out.extend(list(f, arg)?.items.iter().cloned());
            }
            m.make_list(out)
        }
        CoreFn::Range => {
            let (start, end, step) = match args.len() {
                1 => (0, integer(f, &args[0])?, 1),
                2 => (integer(f, &args[0])?, integer(f, &args[1])?, 1),
                _ => (integer(f, &args[0])?, integer(f, &args[1])?, integer(f, &args[2])?),
            };
            if step == 0 {
                return bad_argument(f, "the step is 0");
            }
            // Integers are within ±2^53, so none of this overflows an i64.
            let count = if step > 0 && end > start {
                (end - start + step - 1) / step
            } else if step < 0 && start > end {
                (start - end + (-step) - 1) / (-step)
            } else {
                0
            } as u64;
            // Charged before anything is built.
            m.step(count)?;
            m.mem(1u64.saturating_add(count))?;
            let mut out = Vec::with_capacity(count as usize);
            for i in 0..count as i64 {
                out.push(Value::Num((start + i * step) as f64));
            }
            m.make_list(out)
        }
        CoreFn::Reverse => {
            let items = list(f, &args[0])?;
            let count = items.items.len() as u64;
            m.step(count)?;
            m.mem(1 + count)?;
            m.make_list(items.items.iter().rev().cloned().collect())
        }
        CoreFn::Map | CoreFn::Filter | CoreFn::Reduce => unreachable!("applied by `call`"),
        CoreFn::Has => {
            let entries = object(f, &args[0])?;
            let key = string(f, &args[1])?;
            m.step(key.len() as u64)?;
            Ok(Value::Bool(entries.entries.contains_key(key.as_str())))
        }
        CoreFn::Keys => {
            let entries = object(f, &args[0])?;
            let count = entries.entries.len() as u64;
            m.step(count)?;
            m.mem(1 + count)?;
            m.make_list(entries.entries.keys().cloned().map(Value::Str).collect())
        }
        CoreFn::Values => {
            let entries = object(f, &args[0])?;
            let count = entries.entries.len() as u64;
            m.step(count)?;
            m.mem(1 + count)?;
            m.make_list(entries.entries.values().cloned().collect())
        }
        CoreFn::Assoc => {
            let entries = object(f, &args[0])?;
            let key = string(f, &args[1])?;
            let count = entries.entries.len() as u64;
            m.step(count + key.len() as u64)?;
            let grows = !entries.entries.contains_key(key.as_str());
            m.mem(1 + count + u64::from(grows))?;
            let mut out = entries.entries.clone();
            out.insert(key.clone(), args[2].clone());
            m.make_object(out)
        }
        CoreFn::Dissoc => {
            let entries = object(f, &args[0])?;
            let key = string(f, &args[1])?;
            let count = entries.entries.len() as u64;
            m.step(count + key.len() as u64)?;
            let shrinks = entries.entries.contains_key(key.as_str());
            m.mem(1 + count - u64::from(shrinks))?;
            let mut out = entries.entries.clone();
            out.remove(key.as_str());
            m.make_object(out)
        }
        CoreFn::Merge => {
            let mut steps = 0u64;
            for arg in &args {
                let entries = object(f, arg)?;
                steps = steps
                    .saturating_add(entries.entries.len() as u64)
                    .saturating_add(entries.key_chars);
            }
            m.step(steps)?;
            let mut out: BTreeMap<Str, Value> = BTreeMap::new();
            for arg in &args {
                for (key, value) in &object(f, arg)?.entries {
                    out.insert(key.clone(), value.clone());
                }
            }
            m.mem(1 + out.len() as u64)?;
            m.make_object(out)
        }
    }
}

fn ordering(m: &mut Machine<'_>, f: CoreFn, args: &[Value]) -> Res<Value> {
    let holds = |order: std::cmp::Ordering| match f {
        CoreFn::Lt => order.is_lt(),
        CoreFn::Le => order.is_le(),
        CoreFn::Gt => order.is_gt(),
        _ => order.is_ge(),
    };
    match &args[0] {
        Value::Num(_) => {
            for arg in args {
                number(f, arg)?;
            }
            let mut result = true;
            for pair in args.windows(2) {
                let (a, b) = (number(f, &pair[0])?, number(f, &pair[1])?);
                // Numbers are finite, so they are always comparable.
                let order = a.partial_cmp(&b).expect("finite numbers are ordered");
                result &= holds(order);
            }
            Ok(Value::Bool(result))
        }
        Value::Str(_) => {
            for arg in args {
                string(f, arg)?;
            }
            let mut cost = 0u64;
            for pair in args.windows(2) {
                let (a, b) = (string(f, &pair[0])?, string(f, &pair[1])?);
                cost = cost.saturating_add(a.len().min(b.len()) as u64);
            }
            m.step(cost)?;
            let mut result = true;
            for pair in args.windows(2) {
                let (a, b) = (string(f, &pair[0])?, string(f, &pair[1])?);
                result &= holds(a.cmp(b));
            }
            Ok(Value::Bool(result))
        }
        other => Err(wrong_type(f, "numbers or strings", other)),
    }
}

fn slice(m: &mut Machine<'_>, f: CoreFn, args: &[Value]) -> Res<Value> {
    let length = match &args[0] {
        Value::Str(s) => s.len(),
        Value::List(items) => items.items.len(),
        other => return Err(wrong_type(f, "a string or a list", other)),
    } as i64;
    let start = integer(f, &args[1])?;
    let end = match args.get(2) {
        Some(end) => integer(f, end)?,
        None => length,
    };
    if !(0 <= start && start <= end && end <= length) {
        return bad_argument(f, "needs 0 <= start <= end <= length");
    }
    let (start, end) = (start as usize, end as usize);
    let count = (end - start) as u64;
    match &args[0] {
        Value::Str(s) => {
            m.step(end as u64)?;
            m.mem(1 + count)?;
            let text = s.as_str();
            let mut offsets = text.char_indices().map(|(offset, _)| offset);
            let from = offsets.nth(start).unwrap_or(text.len());
            let to = if end == start {
                from
            } else {
                offsets.nth(end - start - 1).unwrap_or(text.len())
            };
            Ok(Value::Str(Str::with_len(text[from..to].to_string(), end - start)))
        }
        Value::List(items) => {
            m.step(count)?;
            m.mem(1 + count)?;
            m.make_list(items.items[start..end].to_vec())
        }
        _ => unreachable!("checked above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_in_enum_order() {
        for (index, (name, function, least, most)) in TABLE.iter().enumerate() {
            assert_eq!(*function as usize, index, "{name}");
            assert!(least <= most, "{name}");
            assert_eq!(CoreFn::from_name(name), Some(*function));
        }
    }
}
