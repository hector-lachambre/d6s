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

#[test]
fn feedback_must_close_an_existing_path() {
    let source = "dependency \"T\"\npackage a\npackage b\npackage c\na -> b\nb -> c";
    rejects(&format!("{source}\nc -> a"), "cycle");
    rejects(&format!("{source}\na ..> c"), "does not close");
    rejects(&format!("{source}\nb ..> a\nc ..> b"), "one return");
    rejects(&format!("{source}\na -> b"), "unique");
    let svg = drawn(&format!("{source}\nc ..> a")).unwrap();
    assert_eq!(svg.matches(">1 in<").count(), 3);
    assert!(svg.contains(">Cycle<"));
    let svg = drawn(&format!("{source}\na -> c")).unwrap();
    assert!(svg.contains(">2 in<"));
}

#[test]
fn wardley_bands_and_dependencies_are_explicit() {
    let source = "wardley \"T\"\ncomponent a [stage: custom]\ncomponent b [stage: commodity]\na -> b";
    rejects(&format!("{source}\nb -> a"), "cycle");
    rejects(&source.replace("commodity", "commodity, evolving"), "last stage");
    rejects(&source.replace(" [stage: custom]", ""), "needs");
    rejects(&source.replace(" -> ", " ..> "), "directed");
    let svg = drawn(&source.replace("commodity", "custom")).unwrap();
    for title in ["Genesis", "Custom-built", "Product", "Commodity", "Visible", "Invisible"] {
        assert!(svg.contains(&format!(">{title}<")));
    }
}

#[test]
fn component_graphs_support_two_languages_and_long_names() {
    for kind in ["dependency", "wardley"] {
        let source = d6s::starter(kind).unwrap();
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            let input = source
                .replacen('[', &format!("[{options}, "), 1)
                .replace("Parser", "The document parser with a very long name")
                .replace("Timetables", "The municipal and national timetable revisions");
            drawn(&input).unwrap();
        }
    }
}

#[test]
fn wardley_skip_links_clear_the_middle_component() {
    for bands in [["custom"; 3], ["genesis", "custom", "product"]] {
        let [a, b, c] = bands;
        let svg=drawn(&format!("wardley \"T\"\ncomponent a [stage: {a}]\ncomponent b [stage: {b}]\ncomponent c [stage: {c}]\na -> b, c\nb -> c")).unwrap();
        let coords: Vec<_> = svg
            .split("<ellipse cx=\"")
            .skip(1)
            .step_by(2)
            .map(|p| {
                let mut numbers = p.split('"');
                let x = numbers.next().unwrap().parse::<f64>().unwrap();
                let y = numbers.nth(1).unwrap().parse::<f64>().unwrap();
                (x, y)
            })
            .collect();
        let [(ax, ay), (bx, by), (cx, cy)] = coords[..] else {
            panic!("expected three components");
        };
        let d = ((cx - ax) * (by - ay) - (cy - ay) * (bx - ax)).abs() / (cx - ax).hypot(cy - ay);
        assert!(d > 16.0, "clearance {d}");
    }
}

#[test]
fn long_links_and_cycles_use_distinct_ports() {
    for body in ["a -> b\nb -> c, d\na -> c, d", "a -> b\nb -> c\nc ..> b\na -> d", "a -> d\nb -> c"] {
        let svg = drawn(&format!("dependency \"T\"\npackage a\npackage b\npackage c\npackage d\n{body}")).unwrap();
        let mut tips = std::collections::BTreeSet::new();
        for tip in svg.split("transform=\"translate(").skip(1) {
            let at = tip.split(')').next().unwrap();
            assert!(tips.insert(at), "duplicate arrow at {at}");
        }
        assert_eq!(tips.len(), body.matches('>').count() + body.matches(',').count());
    }
}

#[test]
fn opposing_turns_do_not_share_vertical_tracks() {
    let source = "dependency \"T\"\npackage a\npackage b\npackage c\npackage d\na -> d\nb -> c";
    let svg = drawn(source).unwrap();
    let starts: Vec<_> = svg
        .lines()
        .filter(|s| s.starts_with("<path d=\"M") && s.contains("fill=\"none\""))
        .map(|s| s.split_once("\"M").unwrap().1.split_whitespace().next().unwrap())
        .collect();
    let tips: Vec<_> =
        svg.split("transform=\"translate(").skip(1).map(|p| p.split_whitespace().next().unwrap()).collect();
    assert_eq!(starts.len(), 2);
    assert_eq!(tips.len(), 2);
    assert!(tips.iter().all(|tip| !starts.contains(tip)));
}
