//! Times a small filter with the program loaded once, and loaded for each call.
//!
//! `cargo run --release --example filter`

use std::hint::black_box;
use std::time::Instant;

use just_func::{load, run, Data, Entry, Options, Outcome};

const SOURCE: &[u8] = br#"["just-func","0.1",
    ["export","keep",["fn",[["item","object"]],
        ["and",
            [">=",["get",["$","item"],"age"],18],
            ["==",["get",["$","item"],"country"],"TW"]]]]]"#;

/// An object of ten fields. `n` decides whether the filter keeps it.
fn item(n: u32) -> Data {
    let fields = [
        ("id", Data::Number(f64::from(n))),
        ("name", Data::from("someone")),
        ("age", Data::Number(f64::from(n % 60))),
        ("country", Data::from(if n.is_multiple_of(2) { "TW" } else { "JP" })),
        ("active", Data::Bool(true)),
        ("score", Data::Number(0.5)),
        ("city", Data::from("Taipei")),
        ("plan", Data::from("free")),
        ("visits", Data::Number(12.0)),
        ("note", Data::Null),
    ];
    Data::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn measure(label: &str, calls: usize, items: &[Data], call: impl Fn(&Data) -> Outcome) {
    let start = Instant::now();
    let mut kept = 0;
    for argument in items.iter().cycle().take(calls) {
        let outcome = call(black_box(argument));
        if outcome.result.expect("the filter does not fail") == Data::Bool(true) {
            kept += 1;
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{label}: {calls} calls, {kept} kept, {seconds:.3} s, {:.0} ns a call",
        seconds * 1e9 / calls as f64
    );
}

fn main() {
    // Built before the clock starts, and used in turn.
    let items: Vec<Data> = (0..1000).map(item).collect();
    let options = Options::default();
    let loaded = load(SOURCE, &options).expect("the filter loads");
    let usage = loaded.run(Entry::Call("keep", std::slice::from_ref(&items[18]))).usage;
    println!("one call charges {} steps and {} memory", usage.steps, usage.memory);

    measure("loaded once", 1_000_000, &items, |argument| {
        loaded.run(Entry::Call("keep", std::slice::from_ref(argument)))
    });
    measure("loaded each time", 100_000, &items, |argument| {
        run(SOURCE, Entry::Call("keep", std::slice::from_ref(argument)), &options).expect("the run is not refused")
    });
}
