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
    for kind in ["steps", "process", "procedure-chart"] {
        let source = d6s::starter(kind).unwrap();
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn legal_document_transfers_are_explicit() {
    let source = d6s::starter("procedure-chart").unwrap();
    invalid(&source.replace("kind: move", "kind: operation"), "change of office");
    invalid(&source.replace("kind: file", "kind: operation"), "lifecycle");
    invalid(&source.replace("kind: origin", "kind: operation"), "lifecycle");
    invalid(&source.replace("office: staff", "office: other"), "office");
    drawn(&source.replace("kind: file", "kind: destroy")).unwrap();
}

#[test]
fn numbered_steps_require_a_short_sequence() {
    let mut source = String::from("steps \"T\"");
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
    let source = d6s::starter("process").unwrap();
    invalid(&source.replace("lane: author", "lane: other"), "lane");
    invalid(&source.replace("output: \"Article\"", "output: \"\""), "output");
    drawn(&source.replace("lane: author", "lane: editor")).unwrap();
}

#[test]
fn long_transfer_ids_and_long_names_remain_visible() {
    let source = d6s::starter("procedure-chart").unwrap();
    let svg = drawn(
        &source
            .replace("action send", &format!("action {}", "transfer".repeat(7)))
            .replace("kind: file", "kind: destroy"),
    )
    .unwrap();
    assert!(svg.contains(">Destruction<"));
    let source = d6s::starter("steps").unwrap();
    drawn(&source.replace("Edit", &"X".repeat(60))).unwrap();
}
