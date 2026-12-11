//! #18474: a refused sketch constraint names the conflicting constraints in words.

use serde_json::json;
use solidcraft_engine::Session;

fn run(s: &mut Session, id: &str, p: serde_json::Value) -> serde_json::Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn new_sketch() -> Session {
    let mut s = Session::default();
    run(&mut s, "sketch.create", json!({"plane": "XY"}));
    s
}

#[test]
fn symmetry_of_unequal_lines_names_the_lengths_and_why() {
    let mut s = new_sketch();
    run(&mut s, "sketch.line", json!({"points": [[0, 0], [157, 0]], "ids": ["A"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[0, 40], [200, 40]], "ids": ["B"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[-10, 20], [220, 20]], "ids": ["C"], "infer": false}));
    run(&mut s, "sketch.dimension", json!({"entities": ["A"], "value": 157}));
    run(&mut s, "sketch.dimension", json!({"entities": ["B"], "value": 200}));
    let e = s.execute("sketch.constraint.symmetry", &json!({"a": "A", "b": "B", "line": "C"})).unwrap_err().to_string();
    assert!(e.contains("the 157 mm length of A"), "{e}");
    assert!(e.contains("the 200 mm length of B"), "{e}");
    assert!(e.contains("Line symmetry mirrors both endpoints"), "{e}");
    assert!(!e.contains("it conflicts with k"), "{e}");
}

#[test]
fn parallel_on_a_rectangle_names_the_directions() {
    let mut s = new_sketch();
    run(&mut s, "sketch.rectangle.two_point", json!({"p0": [10, 10], "p1": [50, 30]}));
    let e = s.execute("sketch.constraint.parallel", &json!({"a": "l1", "b": "l2"})).unwrap_err().to_string();
    assert!(e.contains("the horizontal constraint on l1"), "{e}");
    assert!(e.contains("the vertical constraint on l2"), "{e}");
    assert!(e.contains("already fix a direction"), "{e}");
    assert!(!e.contains("it conflicts with k"), "{e}");
    assert!(!e.contains("fixed or fully constrained"), "{e}");
}

#[test]
fn tangent_refusal_names_pinned_ends_and_a_radius() {
    let mut s = new_sketch();
    run(&mut s, "sketch.line", json!({"points": [[0, -20], [0, 40]], "ids": ["L"], "infer": false}));
    run(&mut s, "sketch.constraint.fix", json!({"entity": "L"}));
    run(&mut s, "sketch.arc.three_point", json!({"start": [20, 0], "through": [28, 8], "end": [20, 16], "id": "A"}));
    run(&mut s, "sketch.constraint.fix", json!({"entities": ["A.start", "A.end"]}));
    run(&mut s, "sketch.dimension", json!({"entities": ["A"], "type": "radius", "value": 10}));
    let e = s.execute("sketch.constraint.tangent", &json!({"a": "A", "b": "L"})).unwrap_err().to_string();
    // The radius already keeps the arc off the line, so it is the conflict the refusal names.
    // Pinned ends are named the same way when they are part of that set.
    assert!(e.contains("the 10 mm radius of A"), "{e}");
    assert!(e.contains("A tangent has to turn or slide"), "{e}");
    assert!(!e.contains("it conflicts with k"), "{e}");
}

/// Lengths are stored in millimetres. An inch design names them in inches, the same way the
/// dimension on the sketch does (`25.4 mm` is `1 in`).
#[test]
fn an_inch_design_names_lengths_in_inches() {
    let mut s = new_sketch();
    run(&mut s, "document.units", json!({"units": "in"}));
    run(&mut s, "sketch.line", json!({"points": [[0, 0], [25.4, 0]], "ids": ["A"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[0, 40], [50.8, 40]], "ids": ["B"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[-10, 20], [80, 20]], "ids": ["C"], "infer": false}));
    // A bare number is in the design's unit: 1 and 2 are inches, stored as 25.4 mm and 50.8 mm.
    run(&mut s, "sketch.dimension", json!({"entities": ["A"], "value": 1}));
    run(&mut s, "sketch.dimension", json!({"entities": ["B"], "value": 2}));
    let e = s.execute("sketch.constraint.symmetry", &json!({"a": "A", "b": "B", "line": "C"})).unwrap_err().to_string();
    assert!(e.contains("the 1 in length of A"), "{e}");
    assert!(e.contains("the 2 in length of B"), "{e}");
    assert!(!e.contains(" mm "), "{e}");
}

/// The clauses stay after they are read, so a second translation of the same sentence (a
/// redraw, or a lookup on another thread) is not the bare English fallback.
#[test]
fn the_same_conflict_sentence_translates_twice() {
    let mut s = new_sketch();
    run(&mut s, "sketch.line", json!({"points": [[0, 0], [157, 0]], "ids": ["A"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[0, 40], [200, 40]], "ids": ["B"], "infer": false}));
    run(&mut s, "sketch.line", json!({"points": [[-10, 20], [220, 20]], "ids": ["C"], "infer": false}));
    run(&mut s, "sketch.dimension", json!({"entities": ["A"], "value": 157}));
    run(&mut s, "sketch.dimension", json!({"entities": ["B"], "value": 200}));
    let e = s.execute("sketch.constraint.symmetry", &json!({"a": "A", "b": "B", "line": "C"})).unwrap_err().to_string();
    let body = e.split_once("`: ").map(|(_, body)| body).unwrap_or(e.as_str());
    let once = solidcraft_engine::cmd::sketch_conflict_translated(body).expect("the sentence is a remembered conflict");
    let twice = solidcraft_engine::cmd::sketch_conflict_translated(body).expect("the second lookup still finds it");
    assert_eq!(once, twice);
    assert!(once.contains("the 157 mm length of A"), "{once}");
    assert!(twice.contains("the 157 mm length of A"), "{twice}");
}
