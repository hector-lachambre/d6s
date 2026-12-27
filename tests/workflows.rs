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
fn numbered_steps_require_a_short_sequence() {
    let mut source = String::from("flowchart \"T\" [view: steps]");
    for i in 1..=8 {
        source.push_str(&format!("\nstep s{i}"));
        if (3..=7).contains(&i) {
            let svg = drawn(&source).unwrap();
            assert!(svg.contains(&format!(">0{i}<")));
        } else {
            invalid(&source, "three to seven");
        }
    }
}
#[test]
fn steps_have_an_owner_and_an_output() {
    let source = d6s::starter_view("swimlane", "process").unwrap();
    invalid(&source.replace("lane: author", "lane: other"), "lane");
    invalid(&source.replace("output: \"Article\"", "output: \"\""), "output");
    drawn(&source.replace("lane: author", "lane: editor")).unwrap();
}

#[test]
fn long_step_names_remain_visible() {
    let source = d6s::starter_view("flowchart", "steps").unwrap();
    drawn(&source.replace("Edit", &"X".repeat(60))).unwrap();
}

#[test]
fn nested_scopes_form_one_chain() {
    invalid("tree \"T\" [view: nested]\nscope a\nscope b", "one chain");
    invalid("tree \"T\" [view: nested]\nscope a {\nscope b\nscope c\n}", "one chain");
    drawn("tree \"T\" [view: nested]\nscope a {\nscope b\n}").unwrap();
    let source = d6s::starter_view("tree", "nested").unwrap();
    drawn(&source.replace("Release environment", &"R".repeat(62))).unwrap();
}

#[test]
fn one_manager_per_report_and_vacancies_are_explicit() {
    invalid("tree \"T\" [view: org-chart]\nowner a\nowner b", "root owner");
    invalid("tree \"T\" [view: org-chart]\nowner a [contact: \"A\", vacant]", "contact");
    for source in [d6s::starter_view("tree", "nested").unwrap(), d6s::starter_view("tree", "org-chart").unwrap()] {
        let svg = drawn(&source.replacen('[', "[theme: dark, language: fr, ", 1)).unwrap();
        if source.contains("view: org-chart") {
            assert!(svg.contains("Poste vacant"));
        }
    }
    drawn("tree \"T\" [view: org-chart]\nowner lead {\nowner report {\nowner a\nowner b\n}\nowner assistant\n}")
        .unwrap();
}
