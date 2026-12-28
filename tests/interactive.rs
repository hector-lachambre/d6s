use std::path::Path;

use d6s::{Options, compile, compile_interactive};

#[test]
fn interactions_are_deterministic_and_do_not_change_the_composition() {
    for name in ["photo-library", "package-graph", "review"] {
        let source = std::fs::read_to_string(format!("examples/interactive/{name}.d6s")).unwrap();
        let base = Path::new(".");
        let plain = compile(&source, base, &Options::default()).unwrap();
        let (drawing, extra) = compile_interactive(&source, base, &Options::default()).unwrap();
        assert!(drawing.svg == plain.svg && drawing.lock == plain.lock);
        assert!(!drawing.svg.contains("<a "));
        let svg = extra.unwrap();
        let reference =
            |suffix: &str| std::fs::read_to_string(format!("examples/interactive/{name}.{suffix}")).unwrap();
        assert!(svg == reference("interactive.svg"), "{name} interactive drawing changed");
        assert!(plain.svg == reference("svg"), "{name} static drawing changed");
        assert!(svg.contains(":target") && svg.contains(":has(") && svg.contains(":focus-visible"));
        assert!(!svg.contains("<script"));
        let options = Options { lock: drawing.lock, ..Options::default() };
        assert!(compile_interactive(&source, base, &options).unwrap().1.unwrap() == svg);
    }
}

#[test]
fn tooltip_and_link_are_escaped_and_omitted_from_plain_svg() {
    let source = r#"architecture "Quotes"
service api [tooltip: "Input <script> & output", href: "https://example.org/a?x=1&y=2"]"#;
    let (plain, extra) = compile_interactive(source, Path::new("."), &Options::default()).unwrap();
    let svg = extra.unwrap();
    assert!(svg.contains("<title>Input &lt;script&gt; &amp; output</title>"));
    assert!(svg.contains(r#"href="https://example.org/a?x=1&amp;y=2" target="_blank" rel="noopener noreferrer""#));
    assert!(!plain.svg.contains("example.org") && !plain.svg.contains("Input"));
}

#[test]
fn links_require_an_absolute_web_address() {
    for url in [
        "javascript:alert(1)",
        "data:text/html,test",
        "file:///tmp",
        "//example.org",
        "https:///path",
        "https://a b",
        "https://user@example.org",
    ] {
        let source = format!("dependency \"Packages\"\npackage a [href: \"{url}\"]");
        let error = compile(&source, Path::new("."), &Options::default()).unwrap_err();
        assert!(error.message.contains("HTTP"), "{url}");
        assert_eq!(error.span.unwrap().line, 2);
    }
}

#[test]
fn every_fragment_in_a_graph_has_a_unique_destination() {
    for name in [
        "order-processing",
        "collections-inventory",
        "forecast-infrastructure",
        "three-tier-web-application",
        "editor-packages",
        "ticket",
        "recruitment",
        "online-store",
        "geometric-shapes",
        "order-lifecycle",
    ] {
        let path = Path::new("examples").join(format!("{name}.d6s"));
        let source = std::fs::read_to_string(&path).unwrap();
        let lock = std::fs::read_to_string(path.with_extension("d6s.lock")).ok();
        let options = Options { lock, ..Options::default() };
        let (_, interactive) = compile_interactive(&source, Path::new("examples"), &options).unwrap();
        let svg = interactive.expect(name);
        assert!(svg.contains("class=\"pick n") && svg.contains("class=\"pick e"), "{name}");
        for fragment in svg.split("href=\"#d6s-").skip(1) {
            let (id, _) = fragment.split_once('"').unwrap();
            assert_eq!(svg.matches(&format!(" id=\"d6s-{id}\"")).count(), 1, "{name} {id}");
        }
    }
}
