mod common;
use common::drawn;
use std::path::Path;

fn invalid(s: &str, part: &str) {
    let errors = d6s::check(s, Path::new("."));
    assert_eq!(errors.len(), 1, "{s}");
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn assignments_accept_arbitrary_values_and_icons_in_both_layouts() {
    for selector in ["", " [view: badges]"] {
        let base = format!("matrix \"Review\"{selector}\nrow sample [icon: file]\ncolumn a [icon: people]\ncolumn b");
        let text = format!("{base}\nsample -> a, b \"Pending\" [icon: eye]");
        let svg = drawn(&text).unwrap();
        assert_eq!(svg.matches(">Pending<").count(), 2);
        assert_eq!(svg.matches("translate(").count(), 4);
        let other = drawn(&text.replace("eye", "edit")).unwrap();
        assert_ne!(svg, other);
        let none = drawn(&text.replace("eye", "none")).unwrap();
        assert_eq!(none.matches("translate(").count(), 2);
        assert_eq!(none.matches(">Pending<").count(), 2);
        let only = drawn(&format!("{base}\nsample -> b [icon: check]")).unwrap();
        assert!(!only.contains(">None<"));
        assert_eq!(only.matches("translate(").count(), 3);
        drawn(&text.replace("Pending", &"X".repeat(60))).unwrap();
        drawn(&text.replace("eye", "aws/lambda")).unwrap();
        invalid(&text.replace("eye", "xyz"), "unknown icon");
        invalid(&format!("{base}\nsample -> a [icon: none]"), "label or an icon");
        invalid(&format!("{base}\na -> sample \"Ready\""), "row to a column");
        invalid(&format!("{text}\nsample -> a \"Closed\""), "duplicate");
    }
}

#[test]
fn integration_keeps_each_protocol_on_its_interface() {
    let base = "architecture \"T\" [view: integration]\nexternal db\nservice index\nstore warehouse";
    let source = format!("{base}\ndb -> index, warehouse \"JDBC\"");
    assert_eq!(drawn(&source).unwrap().matches(">JDBC<").count(), 2);
    drawn(&source.replace("\"JDBC\"", "")).unwrap();
    invalid(&format!("{base}\ndb -> index \"S3\""), "missing");
    invalid(&format!("{base}\nwarehouse -> index \"HTTP\""), "boundary");
    invalid("architecture \"T\" [view: integration]\ngroup team { service a }", "groups");
}

#[test]
fn gaps_in_any_number_of_stages_remain_visible() {
    let base = "traceability \"T\" [view: table]\nstage origin { item a }\nstage quality {}\nstage output { item b }\nstage audit {}\ntrace first [items: a, b, highlight]";
    let svg = drawn(base).unwrap();
    assert_eq!(svg.matches(">No link<").count(), 2);
    assert!(svg.contains(">Quality<") && svg.contains(">Audit<"));
    invalid(&base.replace("a, b", "a, x"), "unknown trace item");
    invalid(&base.replace("a, b", "a"), "unreferenced");
    let fr = drawn(&base.replace("view: table", "view: table, language: fr")).unwrap();
    assert_eq!(fr.matches(">Aucun lien<").count(), 2);
}

#[test]
fn examples_support_both_languages() {
    for source in [
        d6s::starter_view("traceability", "table").unwrap(),
        d6s::starter_view("matrix", "badges").unwrap(),
        d6s::starter_view("architecture", "integration").unwrap(),
        d6s::starter_view("layers", "columns").unwrap(),
        include_str!("../examples/survey-quality.d6s"),
        d6s::starter("data-flow").unwrap(),
    ] {
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn one_sided_integrations_omit_the_unused_column() {
    let input = "architecture \"T\" [view: integration, numbered]\nexternal db\nservice index\ndb -> index";
    assert!(!drawn(input).unwrap().contains(">Consumers<"));
    let input = "architecture \"T\" [view: integration]\nperson ui\nservice index\nindex -> ui \"REST\"";
    assert!(!drawn(input).unwrap().contains(">Sources<"));
}

#[test]
fn lanes_preserve_groups_and_reject_links_to_the_lane_itself() {
    invalid("architecture \"T\" [view: lanes]\nservice db", "group");
    invalid("architecture \"T\" [view: lanes]\ngroup a {group b {store db}}", "another lane");
    invalid("architecture \"T\" [view: lanes]\ngroup a {store db}\ngroup b {service web}\na -> web", "end on a lane");
    invalid("architecture \"T\" [view: lanes]\ngroup a {store db}\ndb -> db \"CSV\"", "itself");
    drawn("architecture \"T\" [view: lanes]\ngroup a {store db}").unwrap();
    invalid("deployment \"T\"\nenvironment production {\n}", "no element");
}

#[test]
fn columns_accept_layers_with_or_without_components() {
    invalid("layers \"T\" [view: columns]\nacross shared", "no layer");
    invalid("layers \"T\" [view: columns]\ncomponent c", "outside");
    invalid("layers \"T\" [view: medallion]\nlayer a", "cannot be");
    drawn("layers \"T\" [view: columns, numbered]\nlayer a\nlayer b [description: \"A description\", highlight]\nacross shared").unwrap();
    let source = "layers \"T\" [view: columns]\nlayer a {\ncomponent x [icon: store]\ncomponent y\n}\nacross shared {component policy}";
    assert!(d6s::check(source, Path::new(".")).is_empty());
    assert_eq!(drawn(source).unwrap().matches("translate(").count(), 1);
}

#[test]
fn deployments_require_boundaries_and_replica_counts_are_positive() {
    invalid("deployment \"T\"\ninstance api", "environment");
    invalid("deployment \"T\"\nenvironment prod {\ninstance api [replicas: 0]\n}", "positive");
    invalid("deployment \"T\"\nenvironment prod {\nexternal visitor\n}", "outside");
    let svg = drawn("deployment \"T\"\nenvironment prod {\ninstance api [replicas: 12]\n}").unwrap();
    assert!(svg.contains("×12"));
}

#[test]
fn transformations_match_formats_and_locations() {
    let source = d6s::starter("data-flow").unwrap();
    invalid(&source.replace("input: \"IDs\"", "input: \"CSV\""), "must match");
    invalid(&source.replace("lane: ops", "lane: engineering"), "same cell");
    invalid(&source.replace("check -> sum", "check -> audit"), "neighbour");
    invalid(&source.replace("check -> sum", "sum -> check"), "forward");
    invalid(&source.replace("check -> sum", "check -> engineering"), "link tasks");
}

#[test]
fn one_sided_formats_show_their_direction() {
    let source = "data-flow \"T\"\nlane a\nlane b\nstage collect {\ntask x [tool: \"A\", lane: a, input: \"CSV\"]\ntask y [tool: \"B\", lane: b, output: \"CSV\"]\n}\ny -> x";
    let svg = drawn(source).unwrap();
    assert!(svg.contains(">CSV →<") && svg.contains(">→ CSV<"));
    invalid(&format!("{source}\ny -> x"), "transfer");
}
