//! Tests of the host-facing API that the conformance suite cannot express:
//! what the defaults grant, what is refused before a run, and that the deepest
//! programs the budgets allow do not exhaust the native stack.

use std::thread;

use just_func::{
    load, run, Data, Entry, ErrorKind, HostError, Limits, LoadError, Loaded, ModuleSource, Options, Outcome, Refused,
    Registry, RegistryError, Resolver, MAX_DEPTH,
};

fn code(outcome: &Outcome) -> &'static str {
    match &outcome.result {
        Ok(_) => "ok",
        Err(error) => error.code(),
    }
}

fn body(source: &str, options: &Options<'_>) -> Outcome {
    run(source.as_bytes(), Entry::Body, options).expect("the run is not refused")
}

struct OneModule;

impl Resolver for OneModule {
    fn resolve(&self, specifier: &str, _importer: &str) -> Option<ModuleSource> {
        (specifier == "m").then(|| ModuleSource {
            id: "m".to_string(),
            text: br#"["just-func","0.1",["export","v",1]]"#.to_vec(),
        })
    }
}

#[test]
fn the_defaults_grant_nothing() {
    let mut registry = Registry::new();
    registry
        .register("host/secret", 1, |_| Ok(Data::from("secret")))
        .unwrap();

    // Registered, not granted.
    let options = Options {
        registry: Some(&registry),
        ..Options::default()
    };
    let outcome = body(r#"["just-func","0.1",["host/secret"]]"#, &options);
    assert_eq!(code(&outcome), "unknown-identifier");

    // Granted.
    let options = Options {
        registry: Some(&registry),
        grant: &["host/secret"],
        ..Options::default()
    };
    let outcome = body(r#"["just-func","0.1",["host/secret"]]"#, &options);
    assert_eq!(outcome.result, Ok(Data::from("secret")));

    // No resolver: nothing resolves.
    let source = r#"["just-func","0.1",["use","m","m"],["$","m/v"]]"#;
    assert_eq!(code(&body(source, &Options::default())), "module-not-found");
    let options = Options {
        resolver: Some(&OneModule),
        ..Options::default()
    };
    assert_eq!(body(source, &options).result, Ok(Data::Number(1.0)));
}

#[test]
fn a_load_error_charges_nothing() {
    let outcome = body(r#"["just-func","0.1",["nope"]]"#, &Options::default());
    assert_eq!(code(&outcome), "unknown-identifier");
    assert_eq!((outcome.usage.steps, outcome.usage.memory), (0, 0));
}

#[test]
fn a_depth_budget_above_the_maximum_is_refused() {
    let options = Options {
        limits: Limits {
            depth: MAX_DEPTH + 1,
            ..Limits::default()
        },
        ..Options::default()
    };
    let refused = run(br#"["just-func","0.1",1]"#, Entry::Body, &options).unwrap_err();
    assert_eq!(
        refused,
        Refused::DepthBudgetTooLarge {
            requested: MAX_DEPTH + 1,
            supported: MAX_DEPTH
        }
    );
}

#[test]
fn host_function_names_are_qualified_and_unique() {
    let mut registry = Registry::new();
    for name in [
        "now",
        "+",
        "__proto__",
        "Host/now",
        "host/",
        "/now",
        "host//now",
        "host/Now",
        "",
    ] {
        assert_eq!(
            registry.register(name, 0, |_| Ok(Data::Null)),
            Err(RegistryError::NotQualified(name.to_string())),
            "{name}"
        );
    }
    registry.register("time/now", 0, |_| Ok(Data::Null)).unwrap();
    assert_eq!(
        registry.register("time/now", 0, |_| Ok(Data::Null)),
        Err(RegistryError::AlreadyRegistered("time/now".to_string()))
    );
}

#[test]
fn a_host_failure_carries_nothing_of_the_host() {
    let mut registry = Registry::new();
    registry.register("host/fail", 1, |_| Err(HostError)).unwrap();
    let options = Options {
        registry: Some(&registry),
        grant: &["host/fail"],
        ..Options::default()
    };
    let outcome = body(r#"["just-func","0.1",["host/fail"]]"#, &options);
    let error = outcome.result.unwrap_err();
    assert_eq!(error.kind, ErrorKind::HostFailure);
    assert_eq!(error.message, "host function `host/fail` failed");
}

#[test]
fn an_argument_that_is_not_data_is_a_host_failure() {
    let source = br#"["just-func","0.1",["export","f",["fn",["x"],["$","x"]]]]"#;
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let arguments = [Data::List(vec![Data::Number(bad)])];
        let outcome = run(source, Entry::Call("f", &arguments), &Options::default()).unwrap();
        assert_eq!(code(&outcome), "host-failure");
    }
    let arguments = [Data::Number(-0.0)];
    let outcome = run(source, Entry::Call("f", &arguments), &Options::default()).unwrap();
    assert_eq!(outcome.result.map(|data| data.to_json()), Ok("0".to_string()));
}

#[test]
fn host_data_nested_far_past_the_budget_is_an_error_not_a_crash() {
    let mut registry = Registry::new();
    registry
        .register("host/deep", 1, |_| {
            let mut value = Data::List(Vec::new());
            for _ in 0..200_000 {
                value = Data::List(vec![value]);
            }
            Ok(value)
        })
        .unwrap();
    let options = Options {
        registry: Some(&registry),
        grant: &["host/deep"],
        ..Options::default()
    };
    let outcome = body(r#"["just-func","0.1",["host/deep"]]"#, &options);
    assert_eq!(code(&outcome), "depth-limit-exceeded");
}

// ---- the native stack ----
//
// The interpreter recurses once per level of depth, so the depth budget is
// what bounds its use of the native stack. The programs below are the deepest
// the largest budget allows, each stressing a different recursive path. They
// run on a thread whose stack is the size `MAX_DEPTH` is documented to fit.

/// The stack the deepest programs must fit: what the note on `MAX_DEPTH`
/// promises for an optimized build and for an unoptimized one.
const DOCUMENTED_STACK: usize = if cfg!(debug_assertions) {
    2 * 1024 * 1024
} else {
    512 * 1024
};

fn on_a_stack_of(bytes: usize, work: impl FnOnce() + Send + 'static) {
    thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .expect("the thread starts")
        .join()
        .expect("the thread ends without a panic");
}

fn deepest() -> Options<'static> {
    Options {
        limits: Limits {
            depth: MAX_DEPTH,
            steps: 100_000_000,
            memory: 100_000_000,
            source_bytes: 10_000_000,
            ..Limits::default()
        },
        ..Options::default()
    }
}

/// `count` functions, each calling the one before through `how`.
fn chain(count: u32, how: impl Fn(&str) -> String) -> String {
    let mut source = String::from(r#"["just-func","0.1",["def","f0",["fn",["x"],["$","x"]]]"#);
    for i in 1..count {
        source.push_str(&format!(
            r#",["def","f{i}",["fn",["x"],{}]]"#,
            how(&format!("f{}", i - 1))
        ));
    }
    source.push_str(&format!(r#",["f{}",7]]"#, count - 1));
    source
}

/// The deepest programs, each with the outcome it must have: `ok` at the
/// limit, `depth-limit-exceeded` one level past it.
fn deep_programs() -> Vec<(&'static str, String, &'static str)> {
    let max = MAX_DEPTH;
    let mut programs = Vec::new();

    // Sub-expressions nested as deep as the source may nest.
    let nested = |levels: u32| {
        format!(
            r#"["just-func","0.1",{}1{}]"#,
            r#"["+","#.repeat(levels as usize),
            "]".repeat(levels as usize)
        )
    };
    programs.push(("nested", nested(max - 1), "ok"));
    programs.push(("nested+1", nested(max), "depth-limit-exceeded"));
    // The same, stopped when the document is checked: nothing is evaluated.
    programs.push((
        "nested-load",
        nested(max - 1)
            .replace("1]", r#"["$","nope"]]"#)
            .replacen(r#"["+","#, "", 1)
            .replacen("]", "", 1),
        "unknown-identifier",
    ));
    // The same inside a quote: read and turned into a value, never checked or evaluated.
    programs.push((
        "nested-quote",
        nested(max - 2)
            .replacen(r#"["+","#, r#"["length",["quote","#, 1)
            .replacen("]", "]]", 1)
            .replacen(r#"["+","#, "", 1)
            .replacen("]", "", 1),
        "ok",
    ));

    // Conditionals nested the same way, through `if`, `cond`, `and`, `let` and `do` in turn.
    let forms = |levels: u32| {
        let open = [
            r#"["if",true,"#,
            r#"["cond",[true,"#,
            r#"["and","#,
            r#"["let",[["v",1]],"#,
            r#"["do","#,
        ];
        let close = ["]", "]]", "]", "]", "]"];
        let mut source = String::from(r#"["just-func","0.1","#);
        for i in 0..levels as usize {
            source.push_str(open[i % 5]);
        }
        source.push_str("true");
        for i in (0..levels as usize).rev() {
            source.push_str(close[i % 5]);
        }
        source.push(']');
        source
    };
    // A `cond` clause is an array of its own, so the source nests deeper than
    // evaluation does: 5 forms open 6 arrays.
    programs.push(("forms", forms(max * 5 / 6 - 5), "ok"));

    // Closures calling closures: the body of f0 is evaluated at depth `count + 1`.
    let direct = |callee: &str| format!(r#"["{callee}",["$","x"]]"#);
    programs.push(("closures", chain(max - 1, direct), "ok"));
    programs.push(("closures+1", chain(max, direct), "depth-limit-exceeded"));

    // The same through `map`: one more level for the argument of the innermost call.
    let through_map = |callee: &str| format!(r#"["map",["$","{callee}"],["list",["$","x"]]]"#);
    programs.push(("map", chain(max - 2, through_map), "ok"));
    programs.push(("map+1", chain(max - 1, through_map), "depth-limit-exceeded"));

    // And through `reduce` applying `map`, the path with the most native
    // frames per level of depth.
    let through_reduce =
        |callee: &str| format!(r#"["reduce",["$","map"],["$","{callee}"],["list",["list",["$","x"]]]]"#);
    programs.push(("reduce-map", chain(max - 3, through_reduce), "ok"));
    programs.push(("reduce-map+1", chain(max - 2, through_reduce), "depth-limit-exceeded"));

    // Values nested as deep as they can be: built, compared, returned and dropped.
    let values = |levels: u32| {
        format!(
            r#"["just-func","0.1",
                ["def","wrap",["fn",["acc","x"],["list",["$","acc"]]]],
                ["def","a",["reduce",["$","wrap"],["list"],["range",{levels}]]],
                ["def","b",["reduce",["$","wrap"],["list"],["range",{levels}]]],
                ["if",["==",["$","a"],["$","b"]],["$","a"],null]]"#
        )
    };
    programs.push(("values", values(max - 1), "ok"));
    programs.push(("values+1", values(max), "depth-limit-exceeded"));
    programs
}

#[test]
fn the_deepest_programs_fit_the_documented_stack() {
    on_a_stack_of(DOCUMENTED_STACK, || {
        let options = deepest();
        for (label, source, expected) in deep_programs() {
            assert_eq!(code(&body(&source, &options)), expected, "{label}");
        }
    });
}

/// Not a check: a tool for measuring. Runs one of the deep programs on a stack
/// of a given size, and dies with a stack overflow when that is too small.
///
/// ```sh
/// JF_KIND=reduce-map JF_STACK=262144 cargo test --release --test api measure -- --ignored
/// ```
#[test]
#[ignore = "a measuring tool; see its comment"]
fn measure_native_stack() {
    let kind = std::env::var("JF_KIND").expect("JF_KIND names a deep program");
    let bytes: usize = std::env::var("JF_STACK")
        .expect("JF_STACK is a size in bytes")
        .parse()
        .expect("JF_STACK is a size in bytes");
    on_a_stack_of(bytes, move || {
        let options = deepest();
        let (_, source, expected) = deep_programs()
            .into_iter()
            .find(|(label, _, _)| *label == kind)
            .expect("JF_KIND names a deep program");
        assert_eq!(code(&body(&source, &options)), expected);
    });
}

#[test]
fn long_chains_of_closures_are_released_on_a_small_stack() {
    on_a_stack_of(256 * 1024, || {
        let options = Options::default();
        // Each closure holds the one before.
        let closures =
            r#"["just-func","0.1",["reduce",["fn",["acc","x"],["fn",[],["$","acc"]]],null,["range",100000]]]"#;
        assert_eq!(code(&body(closures, &options)), "invalid-result");
        // Each list holds a closure that holds the list before.
        let mixed = r#"["just-func","0.1",
            ["reduce",["fn",["acc","x"],["list",["fn",[],["$","acc"]]]],null,["range",100000]]]"#;
        assert_eq!(code(&body(mixed, &options)), "invalid-result");
        // Each object holds a closure that holds the object before.
        let objects = r#"["just-func","0.1",
            ["reduce",["fn",["acc","x"],{"f":["fn",[],["$","acc"]]}],null,["range",100000]]]"#;
        assert_eq!(code(&body(objects, &options)), "invalid-result");
    });
}

// The suite's fixtures all have two segments, so the longer form is shown here.
#[test]
fn a_qualified_name_may_have_three_segments() {
    let mut registry = Registry::new();
    registry
        .register("math/angle/zero", 0, |_| Ok(Data::Number(0.0)))
        .unwrap();
    let options = Options {
        registry: Some(&registry),
        grant: &["math/angle/zero"],
        ..Options::default()
    };
    let outcome = body(r#"["just-func","0.1",["math/angle/zero"]]"#, &options);
    assert_eq!(outcome.result, Ok(Data::Number(0.0)));
}

/// Runs `loaded` once and checks it against loading and running from nothing.
fn same_as_fresh(loaded: &Loaded<'_>, source: &str, argument: &Data, options: &Options<'_>) -> Outcome {
    let arguments = std::slice::from_ref(argument);
    let outcome = loaded.run(Entry::Call("f", arguments));
    let fresh = run(source.as_bytes(), Entry::Call("f", arguments), options).unwrap();
    assert_eq!(outcome, fresh);
    outcome
}

#[test]
fn each_run_of_a_loaded_program_has_budgets_of_its_own() {
    let source = r#"["just-func","0.1",
        ["def","base",["list",1,2]],
        ["export","f",["fn",[["n","integer"]],["length",["concat",["$","base"],["range",["$","n"]]]]]]]"#;
    for (limits, over) in [
        (
            Limits {
                steps: 40,
                ..Limits::default()
            },
            "step-limit-exceeded",
        ),
        (
            Limits {
                memory: 40,
                ..Limits::default()
            },
            "memory-limit-exceeded",
        ),
    ] {
        let options = Options {
            limits,
            ..Options::default()
        };
        let loaded = load(source.as_bytes(), &options).unwrap();
        let first = same_as_fresh(&loaded, source, &Data::Number(5.0), &options);
        assert_eq!(first.result, Ok(Data::Number(7.0)));

        // A run that goes over, then one that fails, leave nothing behind.
        let big = same_as_fresh(&loaded, source, &Data::Number(1000.0), &options);
        assert_eq!(code(&big), over);
        let wrong = same_as_fresh(&loaded, source, &Data::Bool(true), &options);
        assert_eq!(code(&wrong), "type-mismatch");

        // Many runs that together charge far more than one budget.
        for _ in 0..100 {
            assert_eq!(same_as_fresh(&loaded, source, &Data::Number(5.0), &options), first);
        }
    }
}

#[test]
fn a_run_that_failed_inside_a_function_leaves_it_callable() {
    let source = r#"["just-func","0.1",
        ["def","half",["fn",["d"],["/",1,["$","d"]]]],
        ["export","f",["fn",["d"],["half",["$","d"]]]]]"#;
    let options = Options::default();
    let loaded = load(source.as_bytes(), &options).unwrap();
    let zero = same_as_fresh(&loaded, source, &Data::Number(0.0), &options);
    assert_eq!(code(&zero), "division-by-zero");
    let two = same_as_fresh(&loaded, source, &Data::Number(2.0), &options);
    assert_eq!(two.result, Ok(Data::Number(0.5)));
}

#[test]
fn a_load_error_or_refusal_is_reported_by_load() {
    let error = load(br#"["just-func","0.1",["nope"]]"#, &Options::default()).map(|_| ());
    assert!(matches!(error, Err(LoadError::Invalid(error)) if error.code() == "unknown-identifier"));

    let options = Options {
        limits: Limits {
            depth: MAX_DEPTH + 1,
            ..Limits::default()
        },
        ..Options::default()
    };
    let refused = load(br#"["just-func","0.1",1]"#, &options).map(|_| ());
    assert!(matches!(refused, Err(LoadError::Refused(_))));
}
