//! Numeric charts must keep their geometry and their printed values consistent.

mod common;

use common::drawn;
use std::fmt::Write;
use std::path::Path;

#[track_caller]
fn rejects(source: &str, part: &str) {
    let errors = d6s::check(source, Path::new("."));
    assert_eq!(errors.len(), 1, "{source}");
    assert!(errors[0].message.contains(part), "{errors:?}");
    assert!(errors[0].span.is_some() && errors[0].help.is_some());
}

#[test]
fn columns_have_names_and_must_all_be_present() {
    let source = "heatmap \"T\" [language: fr]\nrow a [changed: 1.125, icon: 0]\ncolumn icon\ncolumn changed";
    let svg = drawn(source).unwrap();
    assert!(svg.contains(">1,125<"));
    assert_eq!(
        svg,
        drawn("heatmap \"T\" [language: fr]\ncolumn icon\ncolumn changed\nrow a [icon: 0, changed: 1.125]").unwrap()
    );
    rejects("heatmap \"T\"\ncolumn mon\nrow a", "no value");
    rejects("heatmap \"T\"\ncolumn mon", "columns and rows");
    rejects("heatmap \"T\"\ncolumn mon\nrow a [mon: -1]", "no sign");
}

#[test]
fn heatmap_text_contrast_holds_across_the_colour_ramp() {
    for theme in ["light", "dark"] {
        let mut source = format!("heatmap \"T\" [theme: {theme}]\n");
        for i in 0..10 {
            writeln!(source, "column c{i}").unwrap();
        }
        for j in 0..11 {
            let entries = (0..10).map(|i| format!("c{i}: {}", i + 10 * j)).collect::<Vec<_>>();
            writeln!(source, "row r{j} [{}]", entries.join(", ")).unwrap();
        }
        drawn(&source).unwrap();
        drawn(&format!("heatmap \"T\" [theme: {theme}]\ncolumn a\nrow b [a: 0]")).unwrap();
    }
}

#[test]
fn line_labels_stay_on_the_page_even_when_all_five_endpoints_coincide() {
    let mut source = format!("line \"T\"\nperiod a\nperiod b \"{}\"\n", "W".repeat(60));
    for i in 0..5 {
        writeln!(source, "series row{i} \"A very long series name {i}\" [a: {i}, b: 0]").unwrap();
    }
    let svg = drawn(&source).unwrap();
    assert!(svg.contains("name 0: 0 · A very long series name 1: 0"));
    rejects(&format!("{source}series last [a: 0, b: 100]"), "1 to 5");
    rejects("line \"T\"\nperiod a", "two periods");
}

#[test]
fn the_area_fill_never_captures_other_series_markers() {
    let svg = drawn(
        "line \"T\"\nperiod jan\nperiod feb\nseries a [jan: 10, feb: 20]\nseries b [jan: 40, feb: 50, highlight]",
    )
    .unwrap();
    assert!(svg.find("opacity=").unwrap() < svg.find("<ellipse ").unwrap());
    assert!(svg.contains("Jan · A: 10"));
}

#[test]
fn scatter_points_retain_true_coordinates_and_share_nearby_tooltips() {
    let svg=drawn("scatter \"T\"\naxis x\naxis y\npoint a [x: 50, y: 50, highlight]\npoint b [x: 50, y: 49]\npoint c [x: 100, y: 100]\npoint d [x: 50, y: 49]").unwrap();
    assert!(svg.contains("B (50, 49) · D (50, 49) · A (50, 50)"));
    let marks: Vec<_> = svg.lines().filter(|l| l.starts_with("<ellipse ")).collect();
    assert_eq!(marks.len(), 4);
    let ordinate =
        |i: usize| marks[i].split_once("cy=\"").unwrap().1.split('"').next().unwrap().parse::<f64>().unwrap();
    assert!((ordinate(1) - ordinate(2) - 4.6).abs() < 0.01);
    rejects("scatter \"T\"\naxis x", "two axes");
    rejects("scatter \"T\"\naxis x\naxis y", "observations");
}

#[test]
fn extreme_values_still_have_distinct_ticks() {
    for value in ["0", "0.000001", "0.000021", "999999999999.999999"] {
        let svg = drawn(&format!("scatter \"T\"\naxis x\naxis y\npoint a [x: {value}, y: {value}]")).unwrap();
        assert!(!svg.contains("NaN"));
    }
}

#[test]
fn waterfall_changes_are_exact_and_subtotals_preserve_the_balance() {
    let svg=drawn("waterfall \"T\" [language: fr]\nstart a [value: 0.1]\ngain b [value: 0.2]\ntotal c\nloss d [value: 0.3]\ntotal e").unwrap();
    assert!(svg.contains(">0,3<") && svg.contains(">−0,3<") && svg.contains(">+0,2<"));
    rejects("waterfall \"T\"\nstart a [value: 0.1]\nloss b [value: 0.2]\ntotal c", "exceeds");
    rejects("waterfall \"T\"\nstart a [value: 1]\ngain b [value: 2]", "closing total");
}

#[test]
fn pyramid_labels_stay_inside_their_tiers() {
    for theme in ["light", "dark"] {
        let source = format!(
            r#"pyramid "Verification" [theme: {theme}]
level system "Cross-platform acceptance tests" [icon: browser, description: "Live data from a staging account"]
level contract "Contract tests" [icon: none]
level service "AnUnbreakableIdentifierThatIsWiderThanTheWrappingLimit" [highlight, description: "Service boundaries"]
level integration "Integration tests" [icon: pipeline]
level component
level unit "Unit tests" [icon: code]"#
        );
        let svg = drawn(&source).unwrap();
        let (size, texts) = common::texts(&svg);
        let background = common::background(&svg);
        let canvas = background.pixel(0, 0).unwrap();
        for text in texts.iter().skip(1) {
            for x in [text.area.left(), text.area.right()] {
                for y in [text.area.top(), text.area.bottom()] {
                    assert_ne!(background.pixel(x as u32, y as u32).unwrap(), canvas, "{}", text.content);
                }
            }
            assert!(
                ((text.area.left() + text.area.right()) / 2.0 - size.width() / 2.0).abs() < 3.0,
                "{}",
                text.content
            );
        }
        assert_eq!(svg.matches("stroke-width=\"1.75\"").count(), 3);
    }
}

#[test]
fn ranks_and_quantitative_stages_are_distinct() {
    drawn("pyramid \"T\"\nlevel end\nlevel integration\nlevel unit").unwrap();
    let svg = drawn("pyramid \"T\"\nstage a [value: 400]\nstage b [value: 100]\nstage c [value: 0]").unwrap();
    assert!(svg.contains("width=\"600\"") && svg.contains("width=\"150\"") && svg.contains("100 · 25%"));
    let inline = drawn("pyramid \"T\"\nstage a [value: 400]\nstage b \"A stage with a title that wraps over two lines\" [value: 300, highlight]\nstage c [value: 200]").unwrap();
    assert!(inline.contains(">300<") && inline.contains(">75%<"));
    let tiny = drawn("pyramid \"T\"\nstage a [value: 1000000]\nstage b [value: 1]\nstage c [value: 0]").unwrap();
    // Three leaders and a single centre mark for the positive subpixel count.
    assert_eq!(tiny.matches("stroke-linecap=\"butt\"").count(), 4);
    rejects("pyramid \"T\"\nstage a [value: 1]\nstage b [value: 2]", "widens");
    rejects("pyramid \"T\"\nlevel a\nstage b [value: 2]", "cannot mix");
    rejects("pyramid \"T\"\nstage a [value: 0]\nstage b [value: 0]", "positive");
}

#[test]
fn chains_of_nearby_observations_share_one_tooltip() {
    let svg=drawn("scatter \"T\"\naxis x\naxis y\npoint a [x: 50, y: 50, highlight]\npoint b [x: 52, y: 50]\npoint c [x: 53.1, y: 50]\npoint d [x: 100, y: 100]").unwrap();
    let tooltip = svg.split("<g><title>").nth(1).unwrap().split("</title>").next().unwrap();
    assert!(["A (50,", "B (52,", "C (53.1,"].iter().all(|s| tooltip.contains(s)));
    assert_eq!(svg.matches("rx=\"3\"").count(), 3);
}

#[test]
fn tiny_changes_have_a_visible_rule_and_amounts_stay_clear_of_zero() {
    for entries in ["start a [value: 1]\ngain b [value: 999999]", "start a [value: 100]\nloss b [value: 95]"] {
        drawn(&format!("waterfall \"T\"\n{entries}\ntotal c")).unwrap();
    }
}

#[test]
fn an_accent_ring_keeps_nearby_points_accessible() {
    let svg=drawn("scatter \"T\"\naxis x\naxis y\npoint a [x: 0, y: 50, highlight]\npoint b [x: 2.3, y: 50]\npoint c [x: 100, y: 100]").unwrap();
    assert!(svg.contains("A (0, 50) · B (2.3, 50)"));
}

#[test]
fn separate_unaccented_markers_keep_independent_tooltips() {
    let svg = drawn(
        "scatter \"T\"\naxis x\naxis y\npoint a [x: 50, y: 50]\npoint b [x: 52.3, y: 50]\npoint d [x: 100, y: 100]",
    )
    .unwrap();
    assert_eq!(svg.matches("<g><title>").count(), 3);
}
