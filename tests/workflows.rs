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

#[test]
fn process_description_checks_arc_types() {
    let base = "sbgn \"T\"\ncompartment region\nspecies a\nprocess p\nempty b\na -> p\np -> b";
    drawn(base).unwrap();
    drawn(&base.replace("a -> p", "a <-> p")).unwrap();
    invalid(&base.replace("a -> p", "a -> b"), "join a species");
    invalid(&base.replace("a -> p", "a ..> p"), "material input");
    invalid(&base.replace("p -> b", "p ..> b"), "modulation");
    invalid(&format!("{base}\nspecies c"), "disconnected");
    invalid(&format!("{base}\np -> a"), "cycle");
}

#[test]
fn process_description_displays_modulators_and_long_arcs() {
    let source = d6s::starter("sbgn").unwrap();
    for theme in ["dark", "light"] {
        let svg = drawn(&source.replacen('[', &format!("[theme: {theme}, "), 1)).unwrap();
        assert!(svg.contains("<ellipse "));
    }
    drawn(&format!("{source}\na -> separate")).unwrap();
}

#[test]
fn modulation_does_not_cover_the_material_input() {
    let svg =
        drawn("sbgn \"T\"\ncompartment region\nspecies s\nspecies m\nprocess p\nspecies x\ns -> p\nm ..> p\np -> x")
            .unwrap();
    let arrow = svg
        .split("transform=\"translate(")
        .nth(1)
        .unwrap()
        .split(')')
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<f64>()
        .unwrap();
    let circle = svg.split(" cy=\"").nth(1).unwrap().split('"').next().unwrap().parse::<f64>().unwrap();
    assert!((circle - arrow).abs() > 14.0);
}

#[test]
fn nested_scopes_form_one_chain() {
    invalid("nested \"T\"\nscope a\nscope b", "one chain");
    invalid("nested \"T\"\nscope a {\nscope b\nscope c\n}", "one chain");
    drawn("nested \"T\"\nscope a {\nscope b\n}").unwrap();
    let source = d6s::starter("nested").unwrap();
    drawn(&source.replace("Release environment", &"R".repeat(62))).unwrap();
}

#[test]
fn one_manager_per_report_and_vacancies_are_explicit() {
    invalid("org-chart \"T\"\nowner a\nowner b", "root owner");
    invalid("org-chart \"T\"\nowner a [contact: \"A\", vacant]", "contact");
    for kind in ["nested", "org-chart"] {
        let source = d6s::starter(kind).unwrap();
        let svg = drawn(&source.replacen('[', "[theme: dark, language: fr, ", 1)).unwrap();
        if kind == "org-chart" {
            assert!(svg.contains("Poste vacant"));
        }
    }
    drawn("org-chart \"T\"\nowner lead {\nowner report {\nowner a\nowner b\n}\nowner assistant\n}").unwrap();
}
