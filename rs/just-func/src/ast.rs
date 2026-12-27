//! Checked programs: what load produces and evaluation walks.
//!
//! Every name is resolved here, once, during load. Evaluation never looks a
//! name up by its text.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::core::CoreFn;
use crate::value::{Str, Value};

pub(crate) enum Expr {
    /// A literal, quoted data, or a core or host function taken as a value.
    Const(Value),
    /// An object expression; entries are in key order.
    Object(Vec<(Str, Expr)>),
    /// A parameter or `let` binding: the number of bindings between its use and it.
    Local(u32),
    /// A definition: module index and slot.
    Global(u32, u32),
    If(Box<(Expr, Expr, Option<Expr>)>),
    Cond(Vec<(Expr, Expr)>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Let(Vec<Expr>, Box<Expr>),
    Do(Vec<Expr>),
    Fn(Rc<FnDef>),
    Call(Callee, Vec<Expr>),
}

/// What the name of a call resolved to.
pub(crate) enum Callee {
    Local(u32),
    Global(u32, u32),
    Core(CoreFn),
    Host(u32),
}

pub(crate) struct FnDef {
    /// Identifies the `fn` expression, for the recursion rule (§5.2).
    pub(crate) site: u32,
    pub(crate) params: Vec<Option<TypeTag>>,
    pub(crate) body: Expr,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeTag {
    Any,
    Null,
    Boolean,
    Number,
    Integer,
    String,
    List,
    Object,
    Function,
}

impl TypeTag {
    pub(crate) fn from_name(name: &str) -> Option<TypeTag> {
        Some(match name {
            "any" => TypeTag::Any,
            "null" => TypeTag::Null,
            "boolean" => TypeTag::Boolean,
            "number" => TypeTag::Number,
            "integer" => TypeTag::Integer,
            "string" => TypeTag::String,
            "list" => TypeTag::List,
            "object" => TypeTag::Object,
            "function" => TypeTag::Function,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            TypeTag::Any => "any",
            TypeTag::Null => "null",
            TypeTag::Boolean => "boolean",
            TypeTag::Number => "number",
            TypeTag::Integer => "integer",
            TypeTag::String => "string",
            TypeTag::List => "list",
            TypeTag::Object => "object",
            TypeTag::Function => "function",
        }
    }

    pub(crate) fn accepts(self, value: &Value) -> bool {
        match (self, value) {
            (TypeTag::Any, _) => true,
            (TypeTag::Null, Value::Null) => true,
            (TypeTag::Boolean, Value::Bool(_)) => true,
            (TypeTag::Number, Value::Num(_)) => true,
            (TypeTag::Integer, Value::Num(n)) => crate::number::is_integer(*n),
            (TypeTag::String, Value::Str(_)) => true,
            (TypeTag::List, Value::List(_)) => true,
            (TypeTag::Object, Value::Obj(_)) => true,
            (TypeTag::Function, Value::Func(_)) => true,
            _ => false,
        }
    }
}

/// One loaded document.
pub(crate) struct Module {
    /// The expressions of the definitions, in order; the index is the slot.
    pub(crate) defs: Vec<Expr>,
    /// Exported names and their slots.
    pub(crate) exports: BTreeMap<String, u32>,
    pub(crate) body: Option<Expr>,
}

/// Everything a run loaded.
pub(crate) struct Program {
    pub(crate) modules: Vec<Module>,
    /// Module indexes in evaluation order: imports before importers, the entry last.
    pub(crate) order: Vec<u32>,
    pub(crate) entry: u32,
    /// Number of `fn` expressions in the program.
    pub(crate) sites: u32,
}
