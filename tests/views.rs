mod common;
use common::drawn;
use std::path::Path;

fn invalid(source: &str, part: &str) {
    let errors = d6s::check(source, Path::new("."));
    assert_eq!(errors.len(), 1, "{source}");
    let error = &errors[0];
    assert!(error.message.contains(part), "{error:?}");
    assert!(error.span.is_some() && error.help.is_some(), "{error:?}");
}

#[test]
fn the_previous_headers_point_to_their_replacements() {
    for (old, kind, view) in [
        ("dp-security-matrix", "matrix", "badges"),
        ("dp-integration", "architecture", "integration"),
        ("requirement-traceability", "traceability", "table"),
        ("it-state", "architecture", "lanes"),
        ("org-chart", "tree", "org-chart"),
        ("nested", "tree", "nested"),
        ("steps", "flowchart", "steps"),
        ("high-level", "layers", "columns"),
        ("process", "swimlane", "process"),
    ] {
        let error = d6s::starter(old).unwrap_err();
        let help = error.help.unwrap();
        assert!(help.contains(&format!("new {kind} example.d6s --view {view}")));
        let source = d6s::starter_view(kind, view).unwrap();
        assert!(source.starts_with(&format!("{kind} \"")));
        assert!(source.lines().next().unwrap().contains(&format!("view: {view}")));
        let svg = drawn(source).unwrap();
        let base = source.replacen(&format!("view: {view}, "), "", 1);
        assert_ne!(base, source);
        assert_ne!(svg, drawn(&base).unwrap(), "{view}");
        assert_eq!(source.lines().skip(1).collect::<Vec<_>>(), base.lines().skip(1).collect::<Vec<_>>());
    }
    for kind in ["medallion", "unit-grid", "polar", "exploded", "axonometric-plan", "sbgn", "procedure-chart"] {
        assert!(d6s::starter(kind).is_err());
    }
}

#[test]
fn views_share_the_family_vocabulary() {
    assert!(d6s::starter_view("tree", "integration").is_err());
    invalid("tree \"T\" [view: steps]", "cannot be");
    drawn("tree \"T\" [view: org-chart, direction: down]\nnode a").unwrap();
    invalid("tree \"T\" [view: nested, view: org-chart]", "twice");
    invalid("tree \"T\" [view: \"org-chart\"]", "word");
    invalid("matrix \"T\" [view: badges]\nrole a", "not a statement");
    invalid("tree \"T\" [view: nested]\nowner root", "not a statement");
    drawn("tree \"T\" [\nsubtitle: \"Team\"\nview: org-chart\n]\nnode manager {\nnode analyst\n}").unwrap();
}

#[test]
fn matrix_supports_unrestricted_values_and_sparse_axes() {
    let base = "matrix \"T\"\ncolumn web\ncolumn tablet [highlight]\ncolumn phone\nrow video\nrow photo";
    let svg = drawn(&format!("{base}\nvideo -> web, tablet \"Native\"\nphoto -> phone \"With adapter\"")).unwrap();
    assert_eq!(svg.matches(">Native<").count(), 2);
    assert!(svg.contains(">With adapter<"));
    assert!(!svg.contains(">None<"));
    invalid("matrix \"T\"\nrow a", "column");
    invalid("matrix \"T\"\ncolumn a", "row");
    invalid(&format!("{base}\nweb -> photo \"y\""), "row to a column");
    invalid(&format!("{base}\nvideo -> wrong \"x\""), "not declared");
    invalid(&format!("{base}\nphoto ..> phone \"x\""), "solid");
    invalid(&format!("{base}\nphoto -> phone \"x\"\nphoto -> phone \"y\""), "duplicate");
    let long = "no-break".repeat(12);
    drawn(&format!("{base}\nphoto -> phone \"{long}\"")).unwrap();
}

#[test]
fn missing_records_do_not_create_implied_links() {
    let base = "traceability \"T\"\nstage input { item a }\nstage model { item b }\nstage report { item c }";
    let source = format!("{base}\ntrace first [items: b, c]\ntrace middle [items: a, c]\ntrace last [items: a, b]");
    let svg = drawn(&source).unwrap();
    assert_eq!(svg.matches(">No link<").count(), 3);
    assert_eq!(svg.matches("translate(").count(), 2);
    assert_eq!(svg.matches(">A<").count(), 2);
    assert_eq!(svg.matches(">a<").count(), 0);
    let fr = drawn(&source.replace("\"T\"", "\"T\" [language: fr, theme: dark]")).unwrap();
    assert_eq!(fr.matches(">Aucun lien<").count(), 3);
    invalid(base, "no traces");
    invalid(&format!("{base}\ntrace t [items: a, a]"), "stage order");
    invalid(&format!("{base}\ntrace t [items: b, a]"), "stage order");
    invalid(&format!("{base}\ntrace t [items: b, other]"), "unknown trace item");
    invalid(&format!("{base}\ntrace t [items: a, c]"), "unreferenced");
    let long = "Unbroken".repeat(7);
    drawn(&source.replace("item b", &format!("item b \"{long}\""))).unwrap();
}

#[test]
fn a_cycle_needs_no_shared_record() {
    let mut source = String::from("loop \"T\"\nstation current [highlight]");
    for i in 2..=8 {
        source.push_str(&format!("\nstation s{i}"));
        if i >= 3 {
            let svg = drawn(&source).unwrap();
            assert_eq!(svg.matches("stroke-dasharray=").count(), 0);
            assert_eq!(svg.matches("translate(").count(), i);
        }
    }
    drawn(&source.replace("station s3", &format!("station s3 \"{}\"", "Unbroken".repeat(7)))).unwrap();
    invalid(&format!("{source}\nhub shared"), "already");
    invalid("loop \"T\"\nhub a\nhub b\nstation x\nstation y\nstation z", "at most one");
}

#[test]
fn locks_do_not_leak_between_different_layouts() {
    let source = "architecture \"T\" [view: lanes]\ngroup first {service sender}\ngroup second {store receiver}\nsender -> receiver";
    let plain = source.replace(" [view: lanes]", "");
    let draw = |text: &str, lock| d6s::compile(text, Path::new("."), &d6s::Options { lock, theme: None }).unwrap();
    let lock = draw(source, None).lock.unwrap();
    let other = draw(&plain, Some(lock.clone())).lock.unwrap();
    assert_ne!(other, lock);
    assert_eq!(draw(source, Some(other)).lock.as_ref(), Some(&lock));
    assert!(draw(source, Some(lock)).lock.is_none());
}

#[test]
fn only_a_shared_graph_layout_can_show_changes() {
    let before = "architecture \"T\" [view: lanes]\ngroup app {service api \"Initial\"}";
    let after = before.replace("Initial", "New");
    let merged = |a: &str, b: &str| d6s::diff(a, b).unwrap().unwrap().source;
    let both = merged(before, &after);
    assert!(both.contains("view: lanes"));
    drawn(&both).unwrap();
    let plain = before.replace(" [view: lanes]", "");
    let changed = merged(&plain, &after);
    assert!(!changed.contains("view:"));
    drawn(&changed).unwrap();
    let tree = "tree \"T\" [view: nested]\nnode root {node child \"Preview\"}";
    let diff = merged(tree, &tree.replace("Preview", "Release"));
    assert!(!diff.contains("view:"));
    drawn(&diff).unwrap();
}
