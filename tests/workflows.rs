mod common;
use common::drawn;
use std::path::Path;
fn invalid(s: &str, part: &str) {
    let errors = d6s::check(s, Path::new("."));
    assert_eq!(errors.len(), 1, "{s}");
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn workflow_examples_are_legible() {
    for source in [d6s::starter_view("flowchart", "steps").unwrap(), d6s::starter_view("swimlane", "process").unwrap()]
    {
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn sequences_use_link_order_and_have_no_arbitrary_length_limit() {
    let mut source = String::from("flowchart \"T\" [view: steps]");
    for i in (1..=10).rev() {
        source.push_str(&format!("\nstep s{i}"));
    }
    for i in (1..10).rev() {
        source.push_str(&format!("\ns{i} -> s{}", i + 1));
    }
    let svg = drawn(&source).unwrap();
    assert!(svg.find(">S1<").unwrap() < svg.find(">S10<").unwrap());
    assert!(svg.contains(">10<"));
    invalid(&format!("{source}\ns1 -> s5"), "continuous");
    invalid(&format!("{source}\ns10 -> s1"), "continuous");
    invalid(&format!("{source}\nstep orphan"), "continuous");
    invalid("flowchart \"T\" [view: steps]\nstep a\nstep b\nstep c\na -> b\nb -> a", "continuous");
    let simple = "flowchart \"T\" [view: steps]\nstep finish\nevent start\nstart -> finish \"Confirmed\"";
    let svg = drawn(simple).unwrap();
    assert!(svg.contains(">Confirmed<"));
    let error = d6s::grid(simple, &d6s::Options::default()).unwrap_err();
    assert!(error.message.contains("`steps` view"));
    invalid(&format!("{simple} [icon: file]"), "not an option");
    invalid(&format!("{simple}\ngrid {{start finish}}"), "fixed layout");
}

#[test]
fn the_process_uses_the_parent_lane_and_explicit_arrows() {
    let source = d6s::starter_view("swimlane", "process").unwrap();
    invalid(&source.replace("amend -> compose", "compose"), "continuous");
    invalid(&format!("{source}\nphase \"Review\" {{ review amend }}"), "phase");
    let s = "swimlane \"T\" [view: process]\nlane a {step last}\nlane b {step middle}\nlane c {step first}\nfirst -> last \"Handoff\"\nlast -> middle";
    assert!(drawn(s).unwrap().contains(">Handoff<"));
}

#[test]
fn long_step_names_remain_visible() {
    let source = d6s::starter_view("flowchart", "steps").unwrap();
    drawn(&source.replace("Edit", &"X".repeat(60))).unwrap();
}

#[test]
fn every_tree_layout_accepts_branches_and_optional_icons() {
    for selector in ["nested", "org-chart"] {
        let header = format!("tree \"T\" [view: {selector}]");
        invalid(&format!("{header}\nnode a\nnode b"), "one root");
        let body = "\nnode a [icon: person] {\nnode b [icon: folder]\nnode c {\nnode d [description: \"Details\", highlight]\nnode e\n}\n}";
        for suffix in ["", ", language: fr, theme: dark"] {
            let svg = drawn(&format!("{}{body}", header.replace(']', &format!("{suffix}]")))).unwrap();
            assert!(svg.contains(">Details<") && svg.contains(">E<"));
            assert_eq!(svg.matches("translate(").count(), 2);
        }
        let source = d6s::starter_view("tree", selector).unwrap();
        drawn(&source.replacen('[', "[theme: dark, language: fr, ", 1)).unwrap();
    }
}

#[test]
fn wide_nested_siblings_wrap_without_losing_children() {
    let mut source = String::from("tree \"T\" [view: nested]\nnode root {");
    for i in 1..=8 {
        source.push_str(&format!("\nnode item{i} {{node sub{i}}}"));
    }
    let svg = drawn(&format!("{source}\n}}")).unwrap();
    assert!(svg.contains(">Sub8<"));
    let source = d6s::starter_view("tree", "nested").unwrap();
    drawn(&source.replace("Release environment", &"R".repeat(62))).unwrap();
}
