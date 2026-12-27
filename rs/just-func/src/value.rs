//! Run-time values (spec/semantics.md §2).

use std::borrow::Borrow;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::ast::FnDef;
use crate::core::CoreFn;
use crate::data::Data;

/// A string with its length in code points, the unit of the language.
#[derive(Clone)]
pub(crate) struct Str(Rc<StrInner>);

struct StrInner {
    chars: usize,
    text: String,
}

impl Str {
    pub(crate) fn new(text: String) -> Str {
        let chars = text.chars().count();
        Str(Rc::new(StrInner { chars, text }))
    }

    /// For callers that already know the length in code points.
    pub(crate) fn with_len(text: String, chars: usize) -> Str {
        debug_assert_eq!(text.chars().count(), chars);
        Str(Rc::new(StrInner { chars, text }))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0.text
    }

    /// Length in code points.
    pub(crate) fn len(&self) -> usize {
        self.0.chars
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Str {}

impl PartialOrd for Str {
    fn partial_cmp(&self, other: &Str) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Str {
    // Byte order of UTF-8 is code point order, the string order of the language.
    fn cmp(&self, other: &Str) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Borrow<str> for Str {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

#[derive(Clone)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(Str),
    List(Rc<ListVal>),
    Obj(Rc<ObjVal>),
    Func(Rc<Func>),
}

pub(crate) struct ListVal {
    pub(crate) items: Vec<Value>,
    pub(crate) nesting: u32,
}

pub(crate) struct ObjVal {
    pub(crate) entries: BTreeMap<Str, Value>,
    pub(crate) nesting: u32,
    /// Total length of the keys, in code points: what comparing them costs.
    pub(crate) key_chars: u64,
}

pub(crate) enum Func {
    Closure(Closure),
    Core(CoreFn),
    /// Index into the granted host functions of the run.
    Host(u32),
}

pub(crate) struct Closure {
    pub(crate) def: Rc<FnDef>,
    pub(crate) env: Env,
}

/// The bindings a closure sees: a persistent list, innermost binding first.
pub(crate) type Env = Option<Rc<EnvNode>>;

pub(crate) struct EnvNode {
    pub(crate) value: Value,
    pub(crate) next: Env,
}

pub(crate) fn lookup(env: &Env, index: u32) -> &Value {
    let mut node = env.as_ref().expect("a resolved local is always bound");
    for _ in 0..index {
        node = node.next.as_ref().expect("a resolved local is always bound");
    }
    &node.value
}

// Dropping must not recurse without bound, or a hostile program could overflow
// the native stack on the way out. Lists and objects are bounded by the depth
// budget. Binding chains and closures are not, so they are released in a loop.

impl Drop for EnvNode {
    fn drop(&mut self) {
        let mut next = self.next.take();
        while let Some(node) = next {
            match Rc::try_unwrap(node) {
                Ok(mut owned) => next = owned.next.take(),
                Err(_) => break,
            }
        }
    }
}

impl Drop for Closure {
    fn drop(&mut self) {
        release_env(self.env.take());
    }
}

thread_local! {
    static RELEASING: Cell<bool> = const { Cell::new(false) };
    static RELEASE_QUEUE: RefCell<Vec<Rc<EnvNode>>> = const { RefCell::new(Vec::new()) };
}

/// Drops the bindings of a closure. A closure found while doing so is queued
/// instead of being dropped from inside the first one.
fn release_env(env: Env) {
    let Some(node) = env else { return };
    if Rc::strong_count(&node) > 1 {
        return;
    }
    let releasing = RELEASING.try_with(|flag| flag.get()).unwrap_or(false);
    if releasing {
        let mut node = Some(node);
        let _ = RELEASE_QUEUE.try_with(|queue| {
            if let Some(node) = node.take() {
                queue.borrow_mut().push(node);
            }
        });
        return;
    }
    if RELEASING.try_with(|flag| flag.set(true)).is_err() {
        return;
    }
    drop(node);
    loop {
        let queued = RELEASE_QUEUE.try_with(|queue| queue.borrow_mut().pop()).unwrap_or(None);
        match queued {
            Some(node) => drop(node),
            None => break,
        }
    }
    let _ = RELEASING.try_with(|flag| flag.set(false));
}

impl Value {
    pub(crate) fn str(text: &str) -> Value {
        Value::Str(Str::new(text.to_string()))
    }

    pub(crate) fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Num(_) => "number",
            Value::Str(_) => "string",
            Value::List(_) => "list",
            Value::Obj(_) => "object",
            Value::Func(_) => "function",
        }
    }

    /// Nesting of a value (§2.6).
    pub(crate) fn nesting(&self) -> u32 {
        match self {
            Value::List(list) => list.nesting,
            Value::Obj(object) => object.nesting,
            _ => 0,
        }
    }

    /// A list, without the nesting check. The caller guarantees the bound.
    pub(crate) fn list_unchecked(items: Vec<Value>) -> Value {
        let nesting = 1 + items.iter().map(Value::nesting).max().unwrap_or(0);
        Value::List(Rc::new(ListVal { items, nesting }))
    }

    /// An object, without the nesting check. The caller guarantees the bound.
    pub(crate) fn object_unchecked(entries: BTreeMap<Str, Value>) -> Value {
        let nesting = 1 + entries.values().map(Value::nesting).max().unwrap_or(0);
        let key_chars = entries.keys().map(|key| key.len() as u64).sum();
        Value::Obj(Rc::new(ObjVal {
            entries,
            nesting,
            key_chars,
        }))
    }

    /// Data from a parsed document as a value. The document is already within
    /// the depth budget and its numbers are already normalized.
    pub(crate) fn from_document(data: &Data) -> Value {
        match data {
            Data::Null => Value::Null,
            Data::Bool(b) => Value::Bool(*b),
            Data::Number(n) => Value::Num(*n),
            Data::String(s) => Value::str(s),
            Data::List(items) => Value::list_unchecked(items.iter().map(Value::from_document).collect()),
            Data::Object(entries) => Value::object_unchecked(
                entries
                    .iter()
                    .map(|(key, value)| (Str::new(key.clone()), Value::from_document(value)))
                    .collect(),
            ),
        }
    }

    /// The value as data and its size (§2.6), or `None` when it is or contains
    /// a function. Recursion is bounded by the depth budget.
    pub(crate) fn to_data(&self) -> Option<(Data, u64)> {
        Some(match self {
            Value::Null => (Data::Null, 1),
            Value::Bool(b) => (Data::Bool(*b), 1),
            Value::Num(n) => (Data::Number(*n), 1),
            Value::Str(s) => (Data::String(s.as_str().to_string()), 1 + s.len() as u64),
            Value::List(list) => {
                let mut size = 1u64;
                let mut items = Vec::with_capacity(list.items.len());
                for item in &list.items {
                    let (data, item_size) = item.to_data()?;
                    size = size.saturating_add(item_size);
                    items.push(data);
                }
                (Data::List(items), size)
            }
            Value::Obj(object) => {
                let mut size = 1u64;
                let mut entries = BTreeMap::new();
                for (key, value) in &object.entries {
                    let (data, value_size) = value.to_data()?;
                    size = size.saturating_add(key.len() as u64).saturating_add(value_size);
                    entries.insert(key.as_str().to_string(), data);
                }
                (Data::Object(entries), size)
            }
            Value::Func(_) => return None,
        })
    }
}
