//! The geometry and the language of area, profile and bit diagrams.

mod common;

use std::fmt::Write;
use std::path::Path;

use common::drawn;
use d6s::{Options, check, compile};

#[track_caller]
fn rejects(source: &str, message: &str) {
    let diagnostics = check(source, Path::new("."));
    assert_eq!(diagnostics.len(), 1, "{source}");
    let diagnostic = &diagnostics[0];
    assert!(diagnostic.message.contains(message), "{source}\n{diagnostic:?}");
    assert!(diagnostic.span.is_some() && diagnostic.help.is_some());
}

fn rectangles(svg: &str) -> Vec<[f64; 4]> {
    svg.lines()
        .filter(|line| line.starts_with("<rect x="))
        .map(|line| {
            ["x", "y", "width", "height"]
                .map(|key| line.split_once(&format!("{key}=\"")).unwrap().1.split('"').next().unwrap().parse().unwrap())
        })
        .collect()
}

#[test]
fn the_starters_are_deterministic_in_both_themes() {
    for kind in ["treemap", "packet", "radar", "unit-grid"] {
        let source = d6s::starter(kind).unwrap();
        for theme in ["light", "dark"] {
            let draw = || compile(source, Path::new("."), &Options { theme: Some(theme.into()), lock: None }).unwrap();
            let result = draw();
            assert!(result.warnings.is_empty() && result.lock.is_none());
            assert!(result.svg == draw().svg);
            assert!(d6s::to_png(&result.svg, 1.0).is_ok());
        }
    }
}

#[test]
fn a_treemap_orders_cells_by_area_and_keeps_small_labels() {
    rejects("treemap \"T\"\nitem a [value: 0]", "no area");
    let svg =
        drawn("treemap \"T\" [language: fr]\nitem a [value: 1.5]\nitem b [value: 3]\nitem c [value: 1.5]").unwrap();
    let boxes = rectangles(&svg);
    let area = |i: usize| boxes[i][2] * boxes[i][3];
    assert!((area(0) / area(1) - 2.0).abs() < 0.001);
    assert!((area(1) - area(2)).abs() < 0.01);
    assert!(svg.find(">A<").unwrap() < svg.find(">C<").unwrap());
    assert!(svg.contains(">1,5<") && svg.contains(">25\u{202f}%<"));
    let small =
        drawn("treemap \"T\"\nitem large [value: 999999999999]\nitem tiny [value: 0.000001, highlight]").unwrap();
    assert!(small.contains(">Tiny<") && small.contains("0.000001"));
}

#[test]
fn fields_obey_the_bit_ruler_and_the_next_row_starts_at_its_absolute_offset() {
    for bits in [8, 16, 32, 64] {
        let svg = drawn(&format!(
            "packet \"T\" [row: {bits}]\nfield a [bits: 1]\nfield b [bits: {}]\nfield c [bits: {bits}]",
            bits - 1
        ))
        .unwrap();
        let fields = rectangles(&svg);
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0][0], fields[2][0]);
        assert!((fields[0][0] + fields[0][2] - fields[1][0]).abs() < 0.02);
        assert!((fields[0][2] * f64::from(bits) - fields[2][2]).abs() < 0.4);
        assert!(svg.contains(&format!(">{bits}–{} / {bits}b<", bits * 2 - 1)));
        assert!(svg.contains(">0 / 1b<"));
    }
}

#[test]
fn fields_must_fill_each_row_exactly() {
    rejects("packet \"T\"", "no fields");
    rejects("packet \"T\" [row: 24]", "cannot be");
    rejects("packet \"T\"\nfield a", "no width");
    rejects("packet \"T\"\nfield a [bits: 0]", "whole bits");
    rejects("packet \"T\"\nfield a [bits: 1.5]", "whole bits");
    rejects("packet \"T\"\nfield a [bits: 15]", "17 unassigned");
    rejects("packet \"T\"\nfield a [bits: 16]\nfield b [bits: 32]", "boundary at bit 32");
}

#[test]
fn series_scores_follow_the_names_of_the_axes() {
    let axes = "axis a\naxis b\naxis c";
    let profile = "series car [c: 70, a: 12.5, b: 0, highlight]";
    let svg = drawn(&format!("radar \"T\" [language: fr]\n{profile}\n{axes}")).unwrap();
    let after = drawn(&format!("radar \"T\" [language: fr]\n{axes}\n{profile}")).unwrap();
    assert!(svg == after);
    assert!(svg.contains(">12,5<"));
    assert_eq!(svg.matches("<ellipse ").count(), 4);
    let other = "series bike [a: 100, b: 0, c: 50, highlight]";
    rejects(&format!("radar \"T\"\n{axes}\n{profile}\n{other}"), "already highlighted");
    rejects("radar \"T\"\naxis a\naxis b", "3 to 5");
    rejects(&format!("radar \"T\"\n{axes}"), "1 to 5");
    rejects(&format!("radar \"T\"\n{axes}\nseries car [a: 1, b: 2]"), "no score");
    rejects(&format!("radar \"T\"\n{axes}\nseries car [a: 101, b: 2, c: 3]"), "0 to 100");
}

#[test]
fn long_profile_names_and_coincident_points_remain_readable() {
    for count in 3..=5 {
        let mut source = String::from("radar \"T\" [theme: dark]\n");
        let mut scores = Vec::new();
        for i in 0..count {
            writeln!(source, "axis a{i} \"A long axis title with several words {i}\"").unwrap();
            scores.push(format!("a{i}: 0"));
        }
        for i in 0..5 {
            writeln!(source, "series s{i} \"Profile number {i}\" [{}]", scores.join(", ")).unwrap();
        }
        drawn(&source).unwrap();
        rejects(&format!("{source}series extra [{}]", scores.join(", ")), "1 to 5");
    }
}

#[test]
fn one_hundred_equal_cells_in_reading_order() {
    for n in [0, 1, 5, 73, 100] {
        let svg = drawn(&format!("unit-grid \"T\"\nitem passed [value: {n}]")).unwrap();
        let cells = rectangles(&svg);
        assert_eq!(cells.len(), 100);
        for (i, c) in cells.iter().enumerate() {
            assert_eq!(c[2..], cells[0][2..]);
            assert_eq!(c[0], cells[i % 10][0]);
            assert_eq!(c[1], cells[i / 10 * 10][1]);
        }
        assert_eq!(svg.lines().filter(|line| line.starts_with("<rect x=") && line.contains("#15253B")).count(), n);
        assert!(svg.contains(&format!(">{n}%<")));
    }
    rejects("unit-grid \"T\"\nitem a [value: 101]", "whole number");
    rejects("unit-grid \"T\"\nitem a [value: 0.5]", "whole number");
    rejects("unit-grid \"T\"\nitem a [value: 0, highlight]", "no filled cell");
    rejects("unit-grid \"T\"\nitem a [value: 1]\nitem b [value: 99]", "exactly one");
}

#[test]
fn an_axis_name_cannot_change_a_series_style() {
    drawn("radar \"T\"\naxis icon \"I\"\naxis changed \"J\"\naxis added \"K\"\nseries first \"Measurement\" [icon: 0, changed: 20, added: 100, highlight]").unwrap();
    rejects("radar \"T\"\naxis highlight", "series option");
}

#[test]
fn the_suggested_values_fit_the_current_diagram() {
    let help = |source: &str| check(source, Path::new("."))[0].help.clone().unwrap();
    assert!(help("unit-grid \"T\"\nitem a").contains("value: 73"));
    assert!(help("packet \"T\" [row: 8]").contains("bits: 8"));
    assert!(!help("packet \"T\" [row: 64]\nfield a [bits: 8]\nfield b [bits: 64]").contains("wider"));
}

#[test]
fn an_empty_treemap_is_rejected_and_highlights_have_their_legends() {
    rejects("treemap \"T\"", "no items");
    for kind in ["treemap", "packet", "unit-grid"] {
        let source = d6s::starter(kind).unwrap().replacen(" [", " [legend-highlight: \"Selected\", ", 1);
        assert!(drawn(&source).unwrap().contains(">Selected<"));
    }
}

#[test]
fn narrow_fields_keep_their_offsets_and_align_their_names() {
    let source = r#"packet "Sensor status"
field enabled [bits: 1]
field fault "Sensor fault" [bits: 1, highlight]
field reserved [bits: 2]
field data [bits: 28]"#;
    let svg = drawn(source).unwrap();
    let (_, texts) = common::texts(&svg);
    let at = |s: &str| texts.iter().find(|t| t.content == s).unwrap().area;
    assert!((at("Sensor fault").left() - at("Reserved").left()).abs() < 3.0);
    assert!(at("1 / 1b").right() < at("Sensor fault").left());
    let [x, y, w, h] = rectangles(&svg)[1];
    let marker = at("1");
    assert!(f64::from(marker.left()) > x && f64::from(marker.right()) < x + w);
    assert!(f64::from(marker.top()) > y && f64::from(marker.bottom()) < y + h);
}

#[test]
fn dense_labels_and_large_numbers_fit_in_both_themes() {
    for theme in ["light", "dark"] {
        for source in [
            r#"unit-grid "Summary" [language: fr]
item all "Transactions verified and ready for settlement" [value: 100, highlight]"#,
            r#"treemap "Storage" [unit: "GiB"]
item data "PostgreSQL database backups" [value: 520]
item logs "Application logs" [value: 132, highlight]
item files "Assets awaiting verification" [value: 69]
item session "Cache" [value: 24]
item auth "Identity service keys" [value: 15]
item staging [value: 9]
item misc "Temporary files" [value: 1]"#,
            r#"radar "Runtime" [language: fr]
axis a "Available compute capacity"
axis b "Message throughput"
axis c "Sustained write speed"
axis d "Available memory"
series server "Data centre" [a: 100, b: 99.999999, c: 20, d: 0]"#,
        ] {
            let input = source.replacen('[', &format!("[theme: {theme}, "), 1);
            drawn(&input).unwrap();
        }
    }
}
