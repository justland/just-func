//! Reference interpreter for `just-func` 0.1.
//!
//! The language is defined by `spec/grammar.md` and `spec/semantics.md` at the
//! root of the repository, and checked by the cases in `conformance/`. This
//! crate follows those documents section by section; where they and this code
//! disagree, one of them has a defect.
//!
//! ```
//! use just_func::{run, Data, Entry, Options};
//!
//! let source = br#"["just-func", "0.1",
//!     ["export", "greet", ["fn", [["name", "string"]], ["str", "hello, ", ["$", "name"]]]]]"#;
//! let arguments = [Data::from("Homa")];
//! let outcome = run(source, Entry::Call("greet", &arguments), &Options::default()).unwrap();
//! assert_eq!(outcome.result.unwrap(), Data::from("hello, Homa"));
//! ```
//!
//! A program can only compute. It reads no clock, file, network or environment
//! unless the host registers a function for that and grants it to the run.
//! Every run is bounded by the budgets in [`Limits`].

#![forbid(unsafe_code)]

mod ast;
mod core;
mod data;
mod error;
mod eval;
mod host;
mod json;
mod load;
mod names;
mod number;
mod value;

use std::collections::BTreeMap;

pub use crate::core::core_function_names;
pub use crate::data::Data;
pub use crate::error::{Error, ErrorKind};
pub use crate::host::{
    HostError, Limits, ModuleSource, NoModules, Refused, Registry, RegistryError, Resolver, MAX_DEPTH,
};
pub use crate::json::parse_json;

/// The language version this crate implements.
pub const VERSION: &str = load::VERSION;

/// What to run in the entry document.
#[derive(Debug, Clone, Copy)]
pub enum Entry<'a> {
    /// Evaluate the body of the document. A document without one gives null.
    Body,
    /// Call an export of the document with these arguments. The arguments are
    /// data: nothing in them is ever evaluated.
    Call(&'a str, &'a [Data]),
}

/// What the host supplies to one run. The default is the safest: no host
/// functions, no modules, default budgets.
#[derive(Clone, Copy, Default)]
pub struct Options<'a> {
    /// The id of the entry document, for the resolver and for import cycles.
    pub entry_id: &'a str,
    /// The host functions the interpreter knows.
    pub registry: Option<&'a Registry>,
    /// The names of the host functions this run may call. A name that is not
    /// in the registry grants nothing.
    pub grant: &'a [&'a str],
    pub limits: Limits,
    /// Finds imported modules. `None` resolves nothing.
    pub resolver: Option<&'a dyn Resolver>,
}

/// What a run charged to its budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    pub steps: u64,
    pub memory: u64,
}

/// The end of a run: one value or one error, and what it cost.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub result: Result<Data, Error>,
    pub usage: Usage,
}

/// A program that was loaded once, to be run any number of times.
///
/// Every run starts from nothing: it has its own counters, evaluates the
/// definitions again, and gives the same outcome as [`run`] with the same
/// source, entry and options, however the runs before it ended. The budgets are
/// those given to [`load`], in full for each run.
///
/// It is neither `Send` nor `Sync`: load one for each thread.
pub struct Loaded<'a> {
    program: ast::Program,
    /// The host functions granted at load, in the order the program names them.
    hosts: Vec<&'a host::HostFn>,
    limits: Limits,
}

/// Why [`load`] gave no program.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    /// The run was refused before it started.
    Refused(Refused),
    /// The program has a load error (spec/semantics.md §3).
    Invalid(Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Refused(refused) => refused.fmt(f),
            LoadError::Invalid(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {}

/// Loads the entry document and what it imports: reads, checks and resolves
/// every name. Nothing is evaluated.
///
/// ```
/// use just_func::{load, Data, Entry, Options};
///
/// let source = br#"["just-func", "0.1", ["export", "adult", ["fn", ["age"], [">=", ["$", "age"], 18]]]]"#;
/// let program = load(source, &Options::default()).unwrap();
/// for (age, adult) in [(17.0, false), (30.0, true)] {
///     let outcome = program.run(Entry::Call("adult", &[Data::Number(age)]));
///     assert_eq!(outcome.result, Ok(Data::Bool(adult)));
/// }
/// ```
///
/// The grant and the resolver are used here and fixed for every run of the
/// result, because names are resolved now.
pub fn load<'a>(source: &[u8], options: &Options<'a>) -> Result<Loaded<'a>, LoadError> {
    let limits = options.limits;
    if limits.depth > MAX_DEPTH {
        return Err(LoadError::Refused(Refused::DepthBudgetTooLarge {
            requested: limits.depth,
            supported: MAX_DEPTH,
        }));
    }

    // The grant: the registry entries this program may use, and nothing else.
    let mut hosts = Vec::new();
    let mut granted = BTreeMap::new();
    if let Some(registry) = options.registry {
        for name in options.grant {
            if granted.contains_key(*name) {
                continue;
            }
            if let Some(function) = registry.functions.get(*name) {
                granted.insert(name.to_string(), hosts.len() as u32);
                hosts.push(function);
            }
        }
    }

    let no_modules = NoModules;
    let config = load::LoadConfig {
        limits: &limits,
        resolver: options.resolver.unwrap_or(&no_modules),
        granted: &granted,
    };
    let program = load::load(options.entry_id, source, &config).map_err(LoadError::Invalid)?;
    Ok(Loaded { program, hosts, limits })
}

impl Loaded<'_> {
    /// Evaluates the entry (spec/semantics.md §11, steps 2 to 5).
    pub fn run(&self, entry: Entry<'_>) -> Outcome {
        let mut machine = eval::Machine::new(&self.program, &self.hosts, self.limits);
        let result = machine.run(match entry {
            Entry::Body => None,
            Entry::Call(name, arguments) => Some((name, arguments)),
        });
        Outcome {
            result,
            usage: Usage {
                steps: machine.steps,
                memory: machine.memory,
            },
        }
    }
}

/// Loads the entry document and what it imports, then evaluates the entry
/// (spec/semantics.md §11). To run one program many times, use [`load`].
///
/// `Err` means the run was refused before it started; a program that fails
/// gives `Ok` with an error in [`Outcome::result`].
pub fn run(source: &[u8], entry: Entry<'_>, options: &Options<'_>) -> Result<Outcome, Refused> {
    match load(source, options) {
        Ok(loaded) => Ok(loaded.run(entry)),
        Err(LoadError::Refused(refused)) => Err(refused),
        Err(LoadError::Invalid(error)) => Ok(Outcome {
            result: Err(error),
            usage: Usage::default(),
        }),
    }
}
