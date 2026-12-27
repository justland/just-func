//! Runs the conformance suite in `conformance/suite` against this interpreter.
//!
//! The suite is data. Its format and the fixtures a runner must provide are
//! described in `conformance/README.md`; this file is the runner for Rust.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use just_func::{
    core_function_names, load, parse_json, run, Data, Entry, ErrorKind, HostError, Limits, LoadError, ModuleSource,
    Options, Outcome, Registry, Resolver, Usage,
};

fn suite_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/suite")
}

/// The host functions every runner provides (conformance/README.md).
fn fixtures(emitted: Rc<RefCell<Vec<Data>>>) -> Registry {
    let mut registry = Registry::new();
    // The last two have a reserved word and a keyword as a segment (D26).
    for name in ["test/echo", "test/eval", "if/then"] {
        registry
            .register(name, 1, |args| match args {
                [value] => Ok(value.clone()),
                _ => Err(HostError),
            })
            .unwrap();
    }
    registry
        .register("test/emit", 1, move |args| match args {
            [value] => {
                emitted.borrow_mut().push(value.clone());
                Ok(Data::Null)
            }
            _ => Err(HostError),
        })
        .unwrap();
    registry.register("test/fail", 1, |_| Err(HostError)).unwrap();
    registry
        .register("test/code", 1, |_| {
            Ok(Data::List(vec![Data::from("+"), Data::Number(1.0), Data::Number(2.0)]))
        })
        .unwrap();
    registry
        .register("test/not-data", 1, |_| Ok(Data::Number(f64::NAN)))
        .unwrap();
    registry
        .register("test/negative-zero", 1, |_| Ok(Data::Number(-0.0)))
        .unwrap();
    registry
        .register("test/deep", 1, |args| match args {
            [Data::Number(n)] if *n >= 1.0 && n.fract() == 0.0 && *n <= 10_000.0 => {
                let mut value = Data::List(Vec::new());
                for _ in 1..(*n as u32) {
                    value = Data::List(vec![value]);
                }
                Ok(value)
            }
            _ => Err(HostError),
        })
        .unwrap();
    registry.register("test/work", 50, |_| Ok(Data::Null)).unwrap();
    registry
}

struct CaseModules(BTreeMap<String, Vec<u8>>);

impl Resolver for CaseModules {
    fn resolve(&self, specifier: &str, _importer: &str) -> Option<ModuleSource> {
        self.0.get(specifier).map(|text| ModuleSource {
            id: specifier.to_string(),
            text: text.clone(),
        })
    }
}

/// A string is source text; any other value is a document to serialize.
fn source_of(value: &Data) -> Vec<u8> {
    match value {
        Data::String(text) => text.as_bytes().to_vec(),
        other => {
            assert_portable(other);
            other.to_json().into_bytes()
        }
    }
}

/// A document given as a value is serialized by each runner with its own JSON
/// writer. Whole numbers from 2^53 up to 1e21 are written as integer tokens by
/// some writers and would then break parsing rule P7, so the suite keeps them
/// out of values and writes such programs as text.
fn assert_portable(value: &Data) {
    match value {
        Data::Number(n) => assert!(
            !(n.fract() == 0.0 && n.abs() > 9_007_199_254_740_991.0 && n.abs() < 1e21),
            "a program value holds {n}, which not every JSON writer keeps valid; write the program as text"
        ),
        Data::List(items) => items.iter().for_each(assert_portable),
        Data::Object(entries) => entries.values().for_each(assert_portable),
        _ => {}
    }
}

fn from_hex(hex: &str) -> Vec<u8> {
    assert!(hex.len() % 2 == 0, "program-hex has an odd length");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("program-hex is hexadecimal"))
        .collect()
}

fn count(value: &Data, what: &str) -> u64 {
    match value {
        Data::Number(n) if *n >= 0.0 && n.fract() == 0.0 => *n as u64,
        _ => panic!("{what} must be a non-negative integer"),
    }
}

const CASE_KEYS: [&str; 13] = [
    "name",
    "expr",
    "program",
    "program-hex",
    "modules",
    "call",
    "args",
    "grant",
    "limits",
    "result",
    "error",
    "usage",
    "emitted",
];

struct Tally {
    cases: usize,
    failures: Vec<String>,
    errors_seen: BTreeSet<String>,
    sources: String,
}

fn run_case(file: &str, case: &Data, tally: &mut Tally) {
    let Data::Object(case) = case else {
        panic!("{file}: a case is an object");
    };
    let name = match case.get("name") {
        Some(Data::String(name)) => name.clone(),
        _ => panic!("{file}: a case has a name"),
    };
    let label = format!("{file}: {name}");
    for key in case.keys() {
        assert!(CASE_KEYS.contains(&key.as_str()), "{label}: unknown key `{key}`");
    }

    let source = match (case.get("expr"), case.get("program"), case.get("program-hex")) {
        (Some(expr), None, None) => source_of(&Data::List(vec![
            Data::from("just-func"),
            Data::from("0.1"),
            expr.clone(),
        ])),
        (None, Some(program), None) => source_of(program),
        (None, None, Some(Data::String(hex))) => from_hex(hex),
        _ => panic!("{label}: exactly one of expr, program, program-hex"),
    };
    tally.sources.push_str(&String::from_utf8_lossy(&source));
    tally.sources.push('\n');

    let mut modules = BTreeMap::new();
    if let Some(Data::Object(entries)) = case.get("modules") {
        for (specifier, document) in entries {
            let text = source_of(document);
            tally.sources.push_str(&String::from_utf8_lossy(&text));
            tally.sources.push('\n');
            modules.insert(specifier.clone(), text);
        }
    }
    let resolver = CaseModules(modules);

    let mut limits = Limits::default();
    if let Some(Data::Object(entries)) = case.get("limits") {
        for (key, value) in entries {
            let value = count(value, "a limit");
            match key.as_str() {
                "steps" => limits.steps = value,
                "depth" => limits.depth = value as u32,
                "memory" => limits.memory = value,
                "output" => limits.output = value,
                "source-bytes" => limits.source_bytes = value,
                other => panic!("{label}: unknown limit `{other}`"),
            }
        }
    }

    let grant: Vec<&str> = match case.get("grant") {
        Some(Data::List(names)) => names
            .iter()
            .map(|name| match name {
                Data::String(name) => name.as_str(),
                _ => panic!("{label}: grant is a list of names"),
            })
            .collect(),
        None => Vec::new(),
        _ => panic!("{label}: grant is a list of names"),
    };

    let arguments: &[Data] = match case.get("args") {
        Some(Data::List(arguments)) => arguments,
        None => &[],
        _ => panic!("{label}: args is a list"),
    };
    let entry = match case.get("call") {
        Some(Data::String(export)) => Entry::Call(export, arguments),
        None => {
            assert!(case.get("args").is_none(), "{label}: args without call");
            Entry::Body
        }
        _ => panic!("{label}: call is the name of an export"),
    };

    let emitted = Rc::new(RefCell::new(Vec::new()));
    let registry = fixtures(emitted.clone());
    let options = Options {
        entry_id: "",
        registry: Some(&registry),
        grant: &grant,
        limits,
        resolver: Some(&resolver),
    };
    let outcome = run(&source, entry, &options).unwrap_or_else(|refused| panic!("{label}: {refused}"));

    // Loading once must give what loading each time gives, also on a second run.
    let mut differs = Vec::new();
    let first_emitted = emitted.replace(Vec::new());
    match load(&source, &options) {
        Ok(loaded) => {
            for nth in ["first", "second"] {
                let again = loaded.run(entry);
                let again_emitted = emitted.replace(Vec::new());
                if again != outcome || again_emitted != first_emitted {
                    differs.push(format!("the {nth} run of the loaded program differs: {again:?}"));
                }
            }
        }
        Err(LoadError::Invalid(error)) => {
            let again = Outcome {
                result: Err(error),
                usage: Usage::default(),
            };
            if again != outcome {
                differs.push(format!("loading alone differs: {again:?}"));
            }
        }
        Err(refused) => panic!("{label}: {refused}"),
    }
    emitted.replace(first_emitted);

    tally.cases += 1;
    tally
        .failures
        .extend(differs.into_iter().map(|d| format!("{label}: {d}")));
    let mut fail = |message: String| tally.failures.push(format!("{label}: {message}"));

    match (case.get("result"), case.get("error")) {
        (Some(expected), None) => match &outcome.result {
            Ok(actual) if actual == expected => {}
            Ok(actual) => fail(format!(
                "expected result {}, got {}",
                expected.to_json(),
                actual.to_json()
            )),
            Err(error) => fail(format!("expected result {}, got error {error}", expected.to_json())),
        },
        (None, Some(Data::String(expected))) => {
            assert!(
                ErrorKind::ALL.iter().any(|kind| kind.code() == expected),
                "{label}: `{expected}` is not an error code"
            );
            tally.errors_seen.insert(expected.clone());
            match &outcome.result {
                Err(error) if error.code() == expected => {}
                Err(error) => fail(format!("expected error {expected}, got {error}")),
                Ok(actual) => fail(format!("expected error {expected}, got result {}", actual.to_json())),
            }
        }
        _ => panic!("{label}: exactly one of result, error"),
    }

    if let Some(Data::Object(usage)) = case.get("usage") {
        assert!(
            case.get("result").is_some(),
            "{label}: usage is checked on success only"
        );
        for (key, value) in usage {
            let expected = count(value, "a usage");
            let actual = match key.as_str() {
                "steps" => outcome.usage.steps,
                "memory" => outcome.usage.memory,
                other => panic!("{label}: unknown usage `{other}`"),
            };
            if actual != expected {
                fail(format!("expected {key} {expected}, got {actual}"));
            }
        }
    }

    if let Some(expected) = case.get("emitted") {
        let actual = Data::List(emitted.borrow().clone());
        if &actual != expected {
            fail(format!(
                "expected emitted {}, got {}",
                expected.to_json(),
                actual.to_json()
            ));
        }
    }
}

#[test]
fn conformance_suite() {
    let mut files: Vec<PathBuf> = fs::read_dir(suite_dir())
        .expect("conformance/suite exists")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "the suite has no files");

    let mut tally = Tally {
        cases: 0,
        failures: Vec::new(),
        errors_seen: BTreeSet::new(),
        sources: String::new(),
    };
    for path in &files {
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let text = fs::read(path).unwrap();
        // The suite itself is read under the parsing profile.
        let document = parse_json(&text, 64).unwrap_or_else(|error| panic!("{file}: {error}"));
        let Data::Object(document) = document else {
            panic!("{file}: a suite file is an object");
        };
        assert!(
            matches!(document.get("description"), Some(Data::String(_))),
            "{file}: a suite file has a description"
        );
        let Some(Data::List(cases)) = document.get("cases") else {
            panic!("{file}: a suite file has cases");
        };
        let mut names = BTreeSet::new();
        for case in cases {
            if let Data::Object(entries) = case {
                if let Some(Data::String(name)) = entries.get("name") {
                    assert!(names.insert(name.clone()), "{file}: duplicate case name `{name}`");
                }
            }
            run_case(&file, case, &mut tally);
        }
    }

    println!(
        "conformance: {} cases in {} files, {} failed",
        tally.cases,
        files.len(),
        tally.failures.len()
    );
    for failure in &tally.failures {
        println!("  FAIL {failure}");
    }
    assert!(
        tally.failures.is_empty(),
        "{} conformance case(s) failed",
        tally.failures.len()
    );

    // The suite must exercise the whole closed list of errors and every core function.
    for kind in ErrorKind::ALL {
        assert!(
            tally.errors_seen.contains(kind.code()),
            "no case expects the error `{}`",
            kind.code()
        );
    }
    for name in core_function_names() {
        assert!(
            tally.sources.contains(&format!("[\"{name}\"")) || tally.sources.contains(&format!("\"$\",\"{name}\"")),
            "no case uses the core function `{name}`"
        );
    }
}
