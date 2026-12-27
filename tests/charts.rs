//! Quantities in bars and sectors, including what happens at zero and at the limits of the scale.

mod common;

use std::fmt::Write;
use std::path::Path;

use common::{Random, drawn};
use d6s::{Options, check, compile};

#[track_caller]
fn error(source: &str, line: usize, message: &str, help: &str) {
    let diagnostics = check(source, Path::new("."));
    assert_eq!(diagnostics.len(), 1, "{source}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic.span.unwrap().line, line);
    assert!(diagnostic.message.contains(message), "{diagnostic:?}");
    assert!(diagnostic.help.as_deref().unwrap_or_default().contains(help), "{diagnostic:?}");
}

#[test]
fn invalid_charts_are_reported_before_rendering() {
    for kind in ["bar", "donut"] {
        let header = format!("{kind} \"T\"");
        error(&header, 1, "no items", "item storage");
        error(&format!("{header}\nitem size"), 2, "has no value", "value: 12.5");
        for number in ["12,1", "12,5, highlight", "1,234.56", "1.234,56"] {
            error(&format!("{header}\nitem size [value: {number}]"), 2, "point", "without a thousands separator");
        }
        error(&format!("{header}\nitem size [value: 0.0000001]"), 2, "too many digits", "6 after");
        error(&format!("{header}\nitem size [value: -1]"), 2, "no sign", "never negative");
    }
    error("donut \"T\"\nitem a [value: 0]\nitem b [value: 0.00]", 2, "total is zero", "positive");
}

#[test]
fn bars_start_together_and_share_a_scale() {
    let svg =
        drawn("bar \"T\" [unit: \"ms\", language: fr]\nitem a [value: 1.5]\nitem b [value: 3]\nitem c [value: 0]")
            .unwrap();
    let bars: Vec<_> = svg.lines().filter(|line| line.starts_with("<rect x=")).collect();
    let attr = |bar: &str, name: &str| -> f64 {
        bar.split_once(&format!("{name}=\"")).unwrap().1.split('"').next().unwrap().parse().unwrap()
    };
    assert_eq!(bars.len(), 5, "three tracks and two filled bars");
    assert!(bars.iter().all(|bar| attr(bar, "x") == attr(bars[0], "x")));
    assert!((attr(bars[1], "width") * 2.0 - attr(bars[3], "width")).abs() < 0.02);
    assert_eq!(attr(bars[0], "width"), attr(bars[3], "width"));
    assert!(svg.contains(">1,5\u{a0}ms<"));
    let empty = drawn("bar \"T\"\nitem a [value: 0]").unwrap();
    assert_eq!(empty.matches("<rect x=").count(), 1);
    assert!(!empty.contains("NaN"));
}

#[test]
fn donut_shares_use_the_exact_total_and_local_decimal_point() {
    let svg = drawn("donut \"T\" [language: fr]\nitem a [value: 0.1]\nitem b [value: 0.2]").unwrap();
    for label in ["0,3", "33,3\u{202f}%", "66,7\u{202f}%"] {
        assert!(svg.contains(&format!(">{label}<")), "{label}");
    }
    let unequal = drawn("donut \"T\"\nitem small [value: 0.000001]\nitem large [value: 999999999999.999999]").unwrap();
    assert!(unequal.contains(">&lt;0.1%<"));
    assert!(unequal.contains(">&gt;99.9%<"));
    assert!(unequal.contains(">1\u{202f}000\u{202f}000\u{202f}000\u{202f}000<"));
}

#[test]
fn one_nonzero_item_fills_the_ring() {
    let svg = drawn("donut \"T\"\nitem a [value: 0]\nitem b [value: 1]").unwrap();
    assert!(svg.contains(">0%<") && svg.contains(">100%<"));
    let pixels = render(&svg);
    let background = pixels.pixel(0, 0).unwrap();
    // Sample all four quarters away from the centre label.
    for (x, y) in [(350, 210), (350, 430), (130, 430), (130, 210)] {
        assert_ne!(pixels.pixel(x, y).unwrap(), background);
    }
}

fn render(svg: &str) -> resvg::tiny_skia::Pixmap {
    resvg::tiny_skia::Pixmap::decode_png(&d6s::to_png(svg, 1.0).unwrap()).unwrap()
}

#[test]
fn the_first_quarter_runs_clockwise_from_the_top() {
    let svg = drawn("donut \"T\"\nitem first [value: 1, highlight]\nitem rest [value: 3]").unwrap();
    let pixels = render(&svg);
    let pixel = |x, y| pixels.pixel(x, y).unwrap();
    // Across both boundaries, just outside the white separator.
    assert_eq!(pixel(250, 164), pixel(396, 310));
    assert_ne!(pixel(250, 164), pixel(230, 164));
    assert_ne!(pixel(396, 310), pixel(396, 330));
    assert_eq!(pixel(230, 164), pixel(396, 330));
}

#[test]
fn adjacent_sectors_have_different_colours_even_across_zeroes_and_at_twelve() {
    for theme in ["light", "dark"] {
        for count in 2..=10 {
            for selected in [None, Some(0), Some(count / 2), Some(count - 1)] {
                let mut source = format!("donut \"T\" [theme: {theme}]\nitem empty [value: 0]\n");
                for i in 0..count {
                    let option = if Some(i) == selected { ", highlight" } else { "" };
                    writeln!(source, "item part-{i} [value: 1{option}]\nitem zero-{i} [value: 0]").unwrap();
                }
                let svg = compile(&source, Path::new("."), &Options::default()).unwrap().svg;
                let fills: Vec<_> = svg
                    .split("<g><title>")
                    .skip(1)
                    .map(|s| s.split_once("fill=\"").unwrap().1.split('"').next().unwrap())
                    .collect();
                assert_eq!(fills.len(), count);
                if let Some(selected) = selected {
                    assert_eq!(fills.iter().filter(|&&color| color == fills[selected]).count(), 1);
                }
                for (i, fill) in fills.iter().enumerate() {
                    assert_ne!(*fill, fills[(i + 1) % count], "{theme}, {count} sectors");
                }
            }
        }
    }
}

#[test]
fn the_two_kinds_accept_each_others_examples_without_a_lock() {
    for kind in ["bar", "donut"] {
        for other in ["bar", "donut"] {
            let source = d6s::starter(kind).unwrap().replacen(kind, other, 1);
            let result = compile(&source, Path::new("."), &Options::default()).unwrap();
            assert!(result.lock.is_none() && result.warnings.is_empty());
        }
    }
}

#[test]
fn labels_and_numbers_stay_legible_in_both_themes() {
    let mut random = Random(31);
    for count in [1, 2, 5, 12, 30] {
        let mut items = String::new();
        for index in 0..count {
            let title = random.pick(&[
                "Storage",
                "Requests processed successfully after more than three retries",
                "Data transfers between availability zones",
                "LongNameWithoutSpacesLongNameWithoutSpaces",
            ]);
            let value = random.pick(&["0.001", "0.5", "999999999999.999999", "12500"]);
            let highlight = if index == 0 { ", highlight" } else { "" };
            writeln!(items, "item row-{index} \"{title}\" [value: {value}{highlight}]").unwrap();
        }
        for kind in ["bar", "donut"] {
            for theme in ["light", "dark"] {
                let header = format!("{kind} \"T\" [theme: {theme}, unit: \"GB\", legend-highlight: \"Selected\"]");
                drawn(&format!("{header}\n{items}")).unwrap();
            }
        }
    }
}

#[test]
fn the_total_and_a_long_unit_stay_inside_the_ring() {
    for amount in ["9999", "10000", "100000", "999999999999.999999"] {
        let source = format!(
            r#"donut "Requests" [unit: "requests per second"]
item requests [value: {amount}]"#
        );
        drawn(&source).unwrap();
    }
}
