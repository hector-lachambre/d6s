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
    let base = "dp-security-matrix \"T\"\nrole viewer\ncomponent catalog";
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
    let base = "dp-integration \"T\"\nsource db\ninterface index\ninterface warehouse";
    let source = format!("{base}\ndb -> index, warehouse \"JDBC\"");
    assert_eq!(drawn(&source).unwrap().matches(">JDBC<").count(), 2);
    invalid(&source.replace("JDBC", ""), "label");
    invalid(&format!("{base}\ndb -> index \"S3\""), "missing");
    invalid(&format!("{base}\nwarehouse -> index \"HTTP\""), "interface connection");
}

#[test]
fn missing_links_are_never_inferred() {
    let base = "requirement-traceability \"T\"\nrequirement first [source: policy]\nsource policy";
    let svg = drawn(base).unwrap();
    assert!(svg.contains(">No verification<"));
    assert!(svg.contains(">No linked element<"));
    invalid(&base.replace("source: policy", "source: policy, test: policy"), "test");
    invalid(&base.replace("source: policy", "source: missing"), "source");
}
#[test]
fn examples_support_both_languages() {
    for kind in ["requirement-traceability", "dp-security-matrix", "dp-integration"] {
        let source = d6s::starter(kind).unwrap();
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
        }
    }
}

#[test]
fn unused_evidence_and_bad_assignments_are_reported_at_their_source() {
    for word in ["test", "source", "design"] {
        invalid(
            &format!("requirement-traceability \"T\"\nsource p\nrequirement a [source: p]\n{word} unused"),
            "unreferenced",
        );
    }
    let input = "dp-security-matrix \"T\"\nrole admin\ncomponent db\nadmin -> db \"invalid\"";
    let errors = d6s::check(input, Path::new("."));
    assert_eq!(errors[0].span.unwrap().line, 4);
}

#[test]
fn one_sided_integrations_omit_the_unused_column() {
    let input = "dp-integration \"T\"\nsource db\ninterface index\ndb -> index \"JDBC\"";
    assert!(!drawn(input).unwrap().contains(">Consumers<"));
    let input = "dp-integration \"T\"\nconsumer ui\ninterface index\nindex -> ui \"REST\"";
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
    invalid("it-state \"T\"\nsystem db", "zones");
    invalid("it-state \"T\"\nzone a {\nsystem db\nsystem web\n}\ndb -> web", "exchange");
    let svg = drawn("it-state \"T\"\nzone a {\nsystem db [issue: \"Aging server\"]\n}").unwrap();
    assert!(svg.contains("Issue"));
}

#[test]
fn empty_groups_and_invalid_annotations_are_rejected() {
    invalid("deployment \"T\"\nenvironment production {\n}", "no element");
    invalid("it-state \"T\"\nzone a {\nsystem db [issue: \" \"]\n}", "blank");
    invalid("it-state \"T\"\nzone a {\nsystem db\n}\ndb -> db \"CSV\"", "itself");
    let svg = drawn("it-state \"T\"\nzone a {\nsystem db [description: \"Server.\", issue: \"Storage\"]\n}").unwrap();
    assert!(!svg.contains("Server.."));
}
