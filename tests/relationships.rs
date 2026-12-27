//! Membership, spine construction and the geometry of circular sequences.
mod common;
use common::drawn;
use std::path::Path;

fn rejects(source: &str, reason: &str) {
    let errors = d6s::check(source, Path::new("."));
    assert_eq!(errors.len(), 1, "{source}");
    assert!(errors[0].message.contains(reason), "{errors:?}");
}

#[test]
fn venn_regions_are_sets_of_names() {
    let two = "venn \"T\"\nset a\nset b\noverlap both [sets: b, a]";
    drawn(two).unwrap();
    rejects(&format!("{two}\noverlap again [sets: a, b]"), "unique combination");
    rejects(&two.replace("b, a", "a, a"), "repeated");
    rejects(&two.replace("b, a", "b, c"), "unknown");
    rejects("venn \"T\"\nset a", "two or three");
    let source = d6s::starter("venn").unwrap();
    for title in ["A long phrase that wraps across multiple lines", "Supercalifragilisticexpialidocious"] {
        drawn(&source.replace("Exhibits", title).replace("Drawing", title)).unwrap();
    }
}

#[test]
fn every_station_has_a_spoke_and_a_successor() {
    let mut source = String::from("loop \"T\"\nhub center \"The shared observations recorded by each team\"");
    for i in 1..=9 {
        source.push_str(&format!("\nstation s{i} \"Observation {i}\""));
        if (3..=8).contains(&i) {
            let svg = drawn(&source).unwrap();
            assert_eq!(svg.matches("stroke-dasharray=").count(), i);
        } else {
            rejects(&source, "three to eight");
        }
    }
}

#[test]
fn fishbones_require_an_effect_and_causes() {
    rejects("fishbone \"T\"\ncategory one {\n}", "one effect");
    rejects("fishbone \"T\"\neffect a\ncategory one {\n}", "needs a cause");
    rejects("fishbone \"T\"\neffect a\ncause x", "belongs");
    let description = "Extensive report of the observed issue ".repeat(4);
    drawn(&format!("fishbone \"T\"\neffect one \"{description}\"\ncategory two {{\ncause three \"{description}\"\n}}"))
        .unwrap();
}

#[test]
fn diagrams_are_legible_in_both_themes() {
    for kind in ["venn", "loop", "fishbone"] {
        let source = d6s::starter(kind).unwrap();
        for theme in ["light", "dark"] {
            drawn(&source.replacen('[', &format!("[theme: {theme}, "), 1)).unwrap();
        }
    }
}

#[test]
fn empty_titles_are_rejected_before_wrapping() {
    rejects("loop \"T\"\nstation a \"\"", "title");
    rejects("fishbone \"T\"\ncategory two {\ncause three \"   \"\n}", "title");
}
