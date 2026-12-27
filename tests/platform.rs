mod common;
use common::drawn;
use std::path::Path;

fn invalid(s: &str, part: &str) {
    let errors = d6s::check(s, Path::new("."));
    assert_eq!(errors.len(), 1, "{s}");
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn no_grant_defaults_to_none() {
    let base = "matrix \"T\" [view: access]\nrole viewer\ncomponent catalog";
    let svg = drawn(base).unwrap();
    assert!(svg.contains(">None<"));
    for label in ["full", "none", "read", "write"] {
        drawn(&format!("{base}\nviewer -> catalog \"{label}\"")).unwrap();
    }
    invalid(&format!("{base}\nviewer -> catalog \"deny\""), "grant");
    invalid(&format!("{base}\ncatalog -> viewer \"read\""), "grant");
    invalid(&format!("{base}\nviewer -> catalog \"read\"\nviewer -> catalog \"write\""), "duplicate");
}

#[test]
fn integration_keeps_each_protocol_on_its_interface() {
    let base = "architecture \"T\" [view: integration]\nsource db\ninterface index\ninterface warehouse";
    let source = format!("{base}\ndb -> index, warehouse \"JDBC\"");
    assert_eq!(drawn(&source).unwrap().matches(">JDBC<").count(), 2);
    invalid(&source.replace("JDBC", ""), "label");
    invalid(&format!("{base}\ndb -> index \"S3\""), "missing");
    invalid(&format!("{base}\nwarehouse -> index \"HTTP\""), "interface connection");
}

#[test]
fn missing_links_are_never_inferred() {
    let base = "traceability \"T\" [view: requirements]\nrequirement first [source: policy]\nsource policy";
    let svg = drawn(base).unwrap();
    assert!(svg.contains(">No verification<"));
    assert!(svg.contains(">No linked element<"));
    invalid(&base.replace("source: policy", "source: policy, test: policy"), "test");
    invalid(&base.replace("source: policy", "source: missing"), "source");
}
#[test]
fn examples_support_both_languages() {
    for source in [
        d6s::starter_view("traceability", "requirements").unwrap(),
        d6s::starter_view("matrix", "access").unwrap(),
        d6s::starter_view("architecture", "integration").unwrap(),
    ] {
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn unused_evidence_and_bad_assignments_are_reported_at_their_source() {
    for word in ["test", "source", "design"] {
        invalid(
            &format!("traceability \"T\" [view: requirements]\nsource p\nrequirement a [source: p]\n{word} unused"),
            "unreferenced",
        );
    }
    let input = "matrix \"T\" [view: access]\nrole admin\ncomponent db\nadmin -> db \"invalid\"";
    let errors = d6s::check(input, Path::new("."));
    assert_eq!(errors[0].span.unwrap().line, 4);
}

#[test]
fn one_sided_integrations_omit_the_unused_column() {
    let input = "architecture \"T\" [view: integration]\nsource db\ninterface index\ndb -> index \"JDBC\"";
    assert!(!drawn(input).unwrap().contains(">Consumers<"));
    let input = "architecture \"T\" [view: integration]\nconsumer ui\ninterface index\nindex -> ui \"REST\"";
    assert!(!drawn(input).unwrap().contains(">Sources<"));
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
fn inventory_requires_zones_and_names_the_exchange() {
    invalid("architecture \"T\" [view: it-state]\nsystem db", "zones");
    invalid("architecture \"T\" [view: it-state]\nzone a {\nsystem db\nsystem web\n}\ndb -> web", "exchange");
    let svg = drawn("architecture \"T\" [view: it-state]\nzone a {\nsystem db [issue: \"Aging server\"]\n}").unwrap();
    assert!(svg.contains("Issue"));
}

#[test]
fn empty_groups_and_invalid_annotations_are_rejected() {
    invalid("deployment \"T\"\nenvironment production {\n}", "no element");
    invalid("architecture \"T\" [view: it-state]\nzone a {\nsystem db [issue: \" \"]\n}", "blank");
    invalid("architecture \"T\" [view: it-state]\nzone a {\nsystem db\n}\ndb -> db \"CSV\"", "itself");
    let svg = drawn(
        "architecture \"T\" [view: it-state]\nzone a {\nsystem db [description: \"Server.\", issue: \"Storage\"]\n}",
    )
    .unwrap();
    assert!(!svg.contains("Server.."));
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
fn platform_starters_are_legible() {
    for source in [
        d6s::starter_view("layers", "high-level").unwrap(),
        d6s::starter_view("layers", "medallion").unwrap(),
        d6s::starter("data-flow").unwrap(),
    ] {
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn stage_contents_and_tier_formats_are_required() {
    invalid("layers \"T\" [view: high-level]\nstage a {\n}", "component");
    invalid("layers \"T\" [view: high-level]\ncomponent c", "belongs");
    invalid("layers \"T\" [view: medallion]\ntier bronze [storage: \"Docs\", tool: \"Import\"]", "format");
    let source = d6s::starter_view("layers", "medallion").unwrap();
    drawn(&source.replace("Original response", &"A narrow line of text ".repeat(5))).unwrap();
}

#[test]
fn one_sided_formats_show_their_direction() {
    let source = "data-flow \"T\"\nlane a\nlane b\nstage collect {\ntask x [tool: \"A\", lane: a, input: \"CSV\"]\ntask y [tool: \"B\", lane: b, output: \"CSV\"]\n}\ny -> x";
    let svg = drawn(source).unwrap();
    assert!(svg.contains(">CSV →<") && svg.contains(">→ CSV<"));
    invalid(&format!("{source}\ny -> x"), "transfer");
    invalid(&d6s::starter_view("layers", "medallion").unwrap().replace("Collector", " "), "tool");
}
