mod common;
use common::drawn;
use std::path::Path;
fn invalid(s: &str, part: &str) {
    let errors = d6s::check(s, Path::new("."));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn sites_require_plots_and_floor_counts() {
    invalid("axonometric-plan \"T\"\nblock a {\n}", "needs a plot");
    invalid("axonometric-plan \"T\"\nsquare a", "needs a block");
    invalid("axonometric-plan \"T\"\nblock a {\nbuilding b\n}", "floors");
    let site = "axonometric-plan \"T\"\nblock a {\nsquare yard\nbuilding b [floors: 8]\n}\nblock c {\nbuilding d [floors: 1]\n}";
    drawn(site).unwrap();
    invalid(&site.replace("8", "9"), "cannot be");
}

#[test]
fn parts_need_three_positive_dimensions() {
    let part = "part base [width: 3, depth: 2, thickness: 1]";
    let source = format!("exploded \"T\"\n{part}\npart top [width: 100, depth: 1, thickness: 1]");
    invalid(&format!("exploded \"T\"\n{part}"), "two to five");
    invalid(&source.replace("width: 3", "width: 0"), "whole number");
    invalid(&source.replace("depth: 2, ", ""), "depth");
    drawn(&source).unwrap();
}

#[test]
fn both_projections_support_both_themes() {
    for kind in ["exploded", "axonometric-plan"] {
        let source = d6s::starter(kind).unwrap();
        for theme in ["light", "dark"] {
            drawn(&source.replacen('[', &format!("[theme: {theme}, "), 1)).unwrap();
        }
    }
}

#[test]
fn tall_neighbours_leave_roof_and_square_labels_clear() {
    for name in ["Covered marketplace", "Station", "The municipal library and meeting rooms"] {
        let source = format!(
            "axonometric-plan \"T\"\nblock rear {{\nsquare a \"{name}\"\nbuilding b [floors: 8]\n}}\nblock front {{\nbuilding c [floors: 8]\nbuilding d [floors: 8]\n}}"
        );
        drawn(&source).unwrap();
    }
}

#[test]
fn leaders_follow_the_right_corner_on_narrow_parts() {
    for (width, depth) in [(1, 100), (18, 10), (10, 18)] {
        let part = format!("[width: {width}, depth: {depth}, thickness: 1]");
        let svg = drawn(&format!("exploded \"T\"\npart a {part}\npart b {part}")).unwrap();
        let (_, text) = common::texts(&svg);
        let y: Vec<_> = svg
            .lines()
            .filter(|s| s.contains("stroke-linecap=\"butt\""))
            .map(|s| {
                s.split_once("\"M")
                    .unwrap()
                    .1
                    .split_once(' ')
                    .unwrap()
                    .1
                    .split_once('L')
                    .unwrap()
                    .0
                    .parse::<f32>()
                    .unwrap()
            })
            .collect();
        assert_eq!(y.len(), 2);
        for (row, leader) in text.iter().skip(1).zip(y) {
            assert!(row.area.top() < leader && row.area.bottom() > leader);
        }
    }
}
