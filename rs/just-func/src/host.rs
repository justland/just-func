//! What a host supplies to a run: budgets, host functions and a module resolver.

use std::collections::BTreeMap;
use std::fmt;

use crate::data::Data;
use crate::names::is_qualified;

/// The largest depth budget this implementation honours. A run asking for more
/// is refused before it starts (spec/semantics.md §9).
///
/// The interpreter recurses on the native stack once per level of depth, so
/// this bound is what keeps a hostile program from overflowing it. At this
/// depth the deepest programs were measured to need about 350 KiB of stack in
/// an optimized build and about 1.3 MiB in an unoptimized one (x86-64 Linux;
/// `tests/api.rs` checks 512 KiB and 2 MiB, and has the tool that measures).
/// The default budget of 128 needs half of that. A host that runs on a smaller
/// stack than this allows for MUST set a smaller depth budget.
pub const MAX_DEPTH: u32 = 256;

/// The budgets of a run (spec/semantics.md §9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub steps: u64,
    pub depth: u32,
    pub memory: u64,
    pub output: u64,
    pub source_bytes: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            steps: 1_000_000,
            depth: 128,
            memory: 1_000_000,
            output: 100_000,
            source_bytes: 262_144,
        }
    }
}

/// A host function failed. The reason stays with the host: nothing of it
/// reaches the program or the error of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostError;

type HostImpl = Box<dyn Fn(&[Data]) -> Result<Data, HostError>>;

pub(crate) struct HostFn {
    pub(crate) name: String,
    pub(crate) cost: u64,
    pub(crate) call: HostImpl,
}

/// The host functions an interpreter knows. Being registered grants nothing:
/// each run names the ones it may call.
#[derive(Default)]
pub struct Registry {
    pub(crate) functions: BTreeMap<String, HostFn>,
}

/// A host function could not be registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Host function names are qualified: `namespace/name`.
    NotQualified(String),
    AlreadyRegistered(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::NotQualified(name) => {
                write!(f, "host function name `{name}` is not of the form namespace/name")
            }
            RegistryError::AlreadyRegistered(name) => {
                write!(f, "host function `{name}` is already registered")
            }
        }
    }
}

impl std::error::Error for RegistryError {}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    /// Registers a host function. `cost` is charged in steps on every call, on
    /// top of the size of the arguments. The function sees data and returns
    /// data; it gets no access to the program or the interpreter.
    pub fn register(
        &mut self,
        name: &str,
        cost: u64,
        function: impl Fn(&[Data]) -> Result<Data, HostError> + 'static,
    ) -> Result<(), RegistryError> {
        if !is_qualified(name) {
            return Err(RegistryError::NotQualified(name.to_string()));
        }
        if self.functions.contains_key(name) {
            return Err(RegistryError::AlreadyRegistered(name.to_string()));
        }
        self.functions.insert(
            name.to_string(),
            HostFn {
                name: name.to_string(),
                cost,
                call: Box::new(function),
            },
        );
        Ok(())
    }
}

/// A module returned by a resolver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleSource {
    /// Identifies the module for the run. Two specifiers that give the same id
    /// share one module.
    pub id: String,
    /// The document, as UTF-8 JSON text.
    pub text: Vec<u8>,
}

/// Finds the module an import names. Supplied by the host; the language gives
/// a specifier no meaning. A resolver must not fetch over a network.
pub trait Resolver {
    fn resolve(&self, specifier: &str, importer: &str) -> Option<ModuleSource>;
}

/// The default resolver: nothing resolves.
pub struct NoModules;

impl Resolver for NoModules {
    fn resolve(&self, _specifier: &str, _importer: &str) -> Option<ModuleSource> {
        None
    }
}

/// A run was refused before it started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The depth budget is above [`MAX_DEPTH`].
    DepthBudgetTooLarge { requested: u32, supported: u32 },
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::DepthBudgetTooLarge { requested, supported } => write!(
                f,
                "a depth budget of {requested} is above the {supported} this implementation supports"
            ),
        }
    }
}

impl std::error::Error for Refused {}
