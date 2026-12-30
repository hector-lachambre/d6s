//! Semantic checks and geometry for column-based diagrams.
mod common;
use common::drawn;
use std::path::Path;

fn rejects(source: &str, part: &str) {
    let errors = d6s::check(source, Path::new("."));
    assert_eq!(errors.len(), 1, "{source}");
    assert!(errors[0].message.contains(part), "{errors:?}");
}

#[test]
fn board_examples_compile_in_both_languages() {
    for kind in ["journey", "kanban", "service-blueprint", "story-map", "event-modeling"] {
        let source = d6s::starter(kind).unwrap();
        for options in ["language: fr, theme: dark", "language: en, theme: light"] {
            let svg = drawn(&source.replacen('[', &format!("[{options}, "), 1)).unwrap();
            assert!(d6s::to_png(&svg, 0.5).is_ok());
        }
    }
}

#[test]
fn stages_have_specific_content() {
    rejects("journey \"T\"\nstage a [feeling: 6]", "cannot be");
    rejects("journey \"T\"\nstage a [feeling: 3]", "action");
    rejects("service-blueprint \"T\"\nstage a [customer: \"A\", frontstage: \"B\"]", "backstage");
    rejects("event-modeling \"T\"\nstage a [command: \"A\", event: \"B\"]", "view");
}

#[test]
fn limits_and_status_are_explicit() {
    let svg=drawn("kanban \"T\"\ncolumn first [limit: 1] {\ncard a [state: waiting]\ncard b [state: blocked]\n}\ncolumn second {\n}").unwrap();
    for label in ["2 / 1 !", "Blocked", "Waiting", "0"] {
        assert!(svg.contains(&format!(">{label}<")));
    }
    rejects("kanban \"T\"\ncard a", "belongs");
    rejects("kanban \"T\"\ncolumn a [limit: 0] {\n}", "positive");
    rejects("kanban \"T\"\ncolumn a {\ncolumn b {\n}\n}", "unexpected");
}

#[test]
fn stories_must_belong_to_an_activity_and_a_release() {
    let source = "story-map \"T\"\nrelease main\nactivity a [step: \"Browse\"] {\nstory b [release: main]\nstory c [release: main]\n}";
    drawn(source).unwrap();
    rejects(&source.replace("release: main", "release: other"), "not a release");
    rejects(&source.replace(" [release: main]", ""), "needs");
}

#[test]
fn long_titles_and_multiline_stages_stay_clear() {
    for title in ["W".repeat(75), "Long event description ".repeat(9)] {
        for kind in ["journey", "service-blueprint", "event-modeling", "story-map", "kanban"] {
            let input = d6s::starter(kind).unwrap();
            let body = input
                .lines()
                .skip(1)
                .map(|s| {
                    s.split('"')
                        .enumerate()
                        .map(|(i, part)| if i % 2 == 1 { title.as_str() } else { part })
                        .collect::<Vec<_>>()
                        .join("\"")
                })
                .collect::<Vec<_>>()
                .join("\n");
            drawn(&format!("{kind} \"T\"\n{body}")).unwrap();
        }
    }
}

#[test]
fn empty_content_is_explicit() {
    rejects("journey \"T\"\nstage a \"\"", "title");
    rejects("journey \"T\"\nstage a [action: \"  \"]", "action");
    let stages = "service-blueprint \"T\"\nstage a [customer: \"C\", frontstage: \"F\", backstage: \"B\"]\nstage b [customer: \"C\", frontstage: \"F\", backstage: \"B\"]";
    let none = drawn(stages).unwrap();
    let one = drawn(&stages.replacen("backstage:", "support: \"Desk\", backstage:", 1)).unwrap();
    let empty = drawn(&stages.replacen("backstage:", "support: \"  \", backstage:", 1)).unwrap();
    assert_eq!(empty, none);
    assert!(!none.contains(">Support<"));
    assert!(one.contains(">Support<"));
    assert_eq!(one.matches("<rect ").count(), none.matches("<rect ").count() + 1);
}

#[test]
fn blocked_cards_keep_the_status_above_the_details() {
    for options in ["theme: light", "theme: dark", "theme: dark, language: fr"] {
        for highlight in ["", ", highlight"] {
            let input = format!(
                r#"kanban "Release" [{options}]
column review "Final acceptance testing" [limit: 1] {{
  card docs "Docs" [state: blocked{highlight}, description: "Pending approval"]
  card build [state: blocked]
  card reviewnotes [state: waiting]
  card signoff [state: done]
}}"#
            );
            let svg = drawn(&input).unwrap();
            let label = if options.contains("language: fr") { "Bloqué" } else { "Blocked" };
            let (_, texts) = common::texts(&svg);
            let statuses: Vec<_> = texts.iter().filter(|t| t.content == label).collect();
            assert_eq!(statuses.len(), 2);
            let title = texts.iter().find(|t| t.content == "Docs").unwrap();
            let reason = texts.iter().find(|t| t.content == "Pending approval").unwrap();
            assert!(title.area.bottom() < statuses[0].area.top());
            assert!(statuses[0].area.bottom() < reason.area.top());
            let expected = if highlight.is_empty() { &statuses[1].color } else { &title.color };
            assert_eq!(&statuses[0].color, expected);
            assert_ne!(statuses[0].color, reason.color);
            let waiting = drawn(&input.replace("state: blocked", "state: waiting")).unwrap();
            assert_eq!(svg.matches("<rect ").count(), waiting.matches("<rect ").count());
            assert_eq!(svg.matches("<ellipse ").count(), 2);
            assert!(svg.contains(">4 / 1 !<"));
        }
    }
}

#[test]
fn long_column_titles_only_expand_their_own_column() {
    let source = r#"kanban "Release"
column review "Review and final acceptance testing" {
  card permit [description: "Missing departure permits"]
}"#;
    let single = drawn(source).unwrap();
    let pair = drawn(&format!("{source}\ncolumn done {{\n}}")).unwrap();
    assert!(pair.contains(">Missing departure permits<"));
    let width = |svg| common::texts(svg).0.width();
    // The second column only adds its minimum width and the gap, rounded to the page grid.
    assert!((width(&pair) - width(&single) - 308.0).abs() < 8.0);
}
