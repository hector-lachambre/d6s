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

#[test]
fn wrapped_steps_keep_every_link_and_label() {
    let mut source = String::from("flowchart \"T\" [view: steps, theme: dark]");
    for i in 0..14 {
        source.push_str(&format!(
            "\nstep s{i} [icon: file, description: \"A detailed description spread over several lines\"]"
        ));
        if i > 0 {
            source.push_str(&format!("\ns{} ..> s{i} \"Link {i}\"", i - 1));
        }
    }
    let svg = drawn(&source).unwrap();
    let (size, texts) = common::texts(&svg);
    assert!(size.width() < 1500.0);
    assert_eq!(texts.iter().filter(|t| t.content.starts_with("Link ")).count(), 13);
    assert_eq!(svg.matches("stroke-dasharray=").count(), 13);
    let at = |s| texts.iter().find(|t| t.content == s).unwrap().area.top();
    assert!(at("14") > at("01"));
}

#[test]
fn long_processes_keep_owners_in_columns_and_actions_in_order() {
    let mut source = String::from("swimlane \"T\" [view: process]\nlane a [icon: person] {");
    for i in 0..10 {
        if i == 5 {
            source.push_str("\n}\nlane b {");
        }
        source.push_str(&format!("\nstep s{i} [description: \"Details\"]"));
    }
    source.push_str("\n}");
    for i in 1..10 {
        source.push_str(&format!("\ns{} ..> s{i} \"Handoff {i}\"", i - 1));
    }
    let svg = drawn(&source).unwrap();
    let (size, texts) = common::texts(&svg);
    assert!(size.width() < size.height());
    assert_eq!(svg.matches("stroke-dasharray=").count(), 9);
    assert_eq!(texts.iter().filter(|t| t.content.starts_with("Handoff ")).count(), 9);
    let at = |s| texts.iter().find(|t| t.content == s).unwrap().area;
    assert!(at("S0").bottom() < at("S1").top());
    assert!(at("S4").right() < at("S5").left());
}

#[test]
fn wide_teams_stack_reports_without_overlapping_siblings() {
    let mut source = String::from("tree \"T\" [view: org-chart]\nnode root {");
    for i in 0..5 {
        source.push_str(&format!("\nnode team{i} {{"));
        for j in 0..4 {
            source.push_str(&format!("\nnode n{i}x{j} {{ node m{i}x{j} [description: \"Team member\"] }}"));
        }
        source.push_str("\n}");
    }
    let svg = drawn(&format!("{source}\n}}")).unwrap();
    let (size, texts) = common::texts(&svg);
    assert!(size.width() < 1700.0);
    assert_eq!(texts.iter().filter(|t| t.content == "Team member").count(), 20);
    let at = |s| texts.iter().find(|t| t.content == s).unwrap().area;
    assert!(at("M0x0").bottom() < at("N0x1").top());
    assert!(at("Team0").right() < at("Team1").left());
}
