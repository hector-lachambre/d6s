mod common;
use common::drawn;
use std::path::Path;

fn invalid(s: &str, part: &str) {
    let errors = d6s::check(s, Path::new("."));
    assert_eq!(errors.len(), 1, "{s}");
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn float_and_finish_use_the_longest_path() {
    let svg = drawn(include_str!("../examples/exhibition-schedule.d6s")).unwrap();
    assert!(svg.contains(">Finish · 8\u{a0}d<"));
    assert_eq!(svg.matches(">Critical<").count(), 5);
    assert_eq!(svg.matches(">TF 1.5<").count(), 2);
    assert!(svg.contains(">LS 2.5<"));
    assert!(svg.contains(">LF 4.5<"));
}

#[test]
fn tied_paths_keep_both_branches_but_not_the_shortcut() {
    let source = r#"schedule-network "Launch" [unit: "h"]
task start [duration: 0.000001]
task a [duration: 0.1]
task b [duration: 0.2]
task c [duration: 0.3]
task end [duration: 1]
start -> a, c, end
a -> b
b, c -> end"#;
    let svg = drawn(source).unwrap();
    assert!(svg.contains(">Finish · 1.300001\u{a0}h<"));
    assert_eq!(svg.matches(">Critical<").count(), 5);
    assert_eq!(svg.matches(r#"stroke-width="3.8""#).count(), 5);
    assert_eq!(svg.matches(r#"stroke-width="1.8""#).count(), 1);
    let svg = drawn(&source.replace("0.3]", "0.299999]")).unwrap();
    assert!(svg.contains(">TF 0.000001<"));
}

#[test]
fn multiple_starts_and_finishes_share_a_deadline() {
    let source = r#"schedule-network "Opening" [unit: "h"]
task a [duration: 1]
task b [duration: 2]
task c [duration: 1]
task d [duration: 3]
a -> c, d
b -> c, d"#;
    let svg = drawn(source).unwrap();
    assert!(svg.contains(">TF 1<"));
    assert!(svg.contains(">TF 2<"));
    assert_eq!(svg.matches(">Critical<").count(), 2);
    let svg = drawn(&source.replace("duration: 1", "duration: 2").replace("duration: 3", "duration: 2")).unwrap();
    assert_eq!(svg.matches(">Critical<").count(), 4);
}

#[test]
fn invalid_networks_have_a_diagnostic() {
    let source = "schedule-network \"T\" [unit: \"d\"]\ntask a [duration: 1]\ntask b [duration: 2]\na -> b";
    invalid(&source.replace("duration: 1", "duration: 0"), "positive");
    invalid(&source.replace("duration: 1", "duration: 0.1234567"), "too many");
    invalid(&source.replace("duration: 1", "duration: 1000000000"), "positive");
    invalid(&source.replace(" [unit: \"d\"]", ""), "time unit");
    invalid(&format!("{source}\na -> b"), "unique");
    invalid(&format!("{source}\nb -> a"), "cycle");
    invalid(&format!("{source}\ntask c [duration: 1]"), "connected");
}

const TABLES: &str = r#"db-schema "Reciprocal references"
table a {
  column aid "id" [type: "int", key]
  column ab [type: "int", ref: bid]
}
table b {
  column bid "id" [type: "INT", unique]
  column ba "ba" [type: "int", ref: aid, cascade]
  index parent "parent" [columns: ba, bid]
}"#;

#[test]
fn opposite_references_have_distinct_ports() {
    let svg = drawn(TABLES).unwrap();
    assert!(svg.contains(">parent (ba, id)<"));
    assert!(svg.contains(">FK · CASCADE<"));
    let ys = arrow_heights(&svg);
    assert_eq!(ys.len(), 2);
    assert!((ys[0] - ys[1]).abs() >= 12.0);
}

fn arrow_heights(svg: &str) -> Vec<f64> {
    svg.lines()
        .filter_map(|line| line.split_once("translate("))
        .map(|(_, tail)| tail.split_once(')').unwrap().0.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect()
}

#[test]
fn opposing_pairs_retain_clearance_between_arrowheads() {
    let source = TABLES.replace("index parent", "column second [type: \"int\", ref: aid]\n index parent");
    let source = format!("{source}\ntable c {{\n column third [type: \"int\", ref: bid]\n}}");
    let svg = drawn(&source).unwrap();
    let ys = arrow_heights(&svg);
    assert_eq!(ys.len(), 4);
    assert!((ys[1] - ys[2]).abs() >= 24.0);
    assert!((ys[0] - ys[3]).abs() >= 24.0);
}

#[test]
fn several_columns_can_reference_the_same_table_key() {
    let mut source = String::from("db-schema \"T\"\ntable users {\n column id [type: \"uuid\", key]\n");
    for id in ["first", "second", "third", "fourth", "fifth"] {
        source.push_str(&format!(" column {id} [type: \"uuid\", ref: id, null]\n"));
    }
    source.push('}');
    let svg = drawn(&source).unwrap();
    assert_eq!(svg.matches(">FK · NULL<").count(), 5);
    assert_eq!(svg.matches("translate(").count(), 5);
}

#[test]
fn schema_rejects_broken_constraints() {
    invalid(&TABLES.replace("key]", "key, null]"), "non-null");
    invalid(&TABLES.replace(", unique", ""), "primary or unique");
    invalid(&TABLES.replace("INT", "text"), "types differ");
    invalid(&TABLES.replace("ref: aid, ", ""), "cascade needs");
    invalid(&TABLES.replace("ba, bid", "ba, ba"), "repeated");
    invalid(&TABLES.replace("ba, bid", "ab, bid"), "belong");
    invalid(&TABLES.replace("index parent", "index other \"parent\" [columns: bid]\n index parent"), "duplicate index");
}

#[test]
fn dense_networks_reserve_slots_for_each_incoming_edge() {
    let mut source = String::from("schedule-network \"T\" [unit: \"h\"]\ntask end [duration: 1]");
    for id in ["a", "b", "c", "d", "e", "f", "g"] {
        source.push_str(&format!("\ntask {id} [duration: 1]\n{id} -> end"));
    }
    let svg = drawn(&source).unwrap();
    assert_eq!(arrow_heights(&svg).len(), 7);
    assert_eq!(svg.matches(">Critical<").count(), 8);
    let svg = drawn(&format!("{source}\na -> b\nb -> c")).unwrap();
    assert_eq!(arrow_heights(&svg).len(), 9);
    assert!(svg.contains(">Finish · 4"));
}
