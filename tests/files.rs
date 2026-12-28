//! The files that come with a source: a composition that a merge has damaged, and the themes people write.

mod common;

use std::path::Path;

use common::Random;
use d6s::{Options, compile};

const SOURCE: &str = "architecture \"Shop\"
service web
service api
store orders
web -> api \"calls\"
api -> orders \"writes\"
";

#[test]
fn a_damaged_composition_never_changes_what_is_drawn() {
    let compiled = |lock: Option<&str>| {
        let options = Options { lock: lock.map(str::to_owned), ..Options::default() };
        compile(SOURCE, Path::new("."), &options).unwrap_or_else(|error| panic!("{lock:?}: {}", error.message))
    };
    let first = compiled(None);
    let lock = first.lock.expect("a composition is found");
    let added = [
        lock.replace("grid {", "service intruder\ngrid {"),
        format!("{lock}service intruder\n"),
        format!("{lock}web -> orders\n"),
        lock.replace("grid {", "grid {\n  intruder"),
        lock.replace('}', "}\nservice intruder {"),
    ];
    for damaged in added {
        let drawing = compiled(Some(&damaged));
        assert_eq!(drawing.svg, first.svg, "{damaged}");
        assert!(drawing.lock.is_some(), "the lock is written again: {damaged}");
    }
    for seed in 0..24 {
        let random = &mut Random(u64::wrapping_mul(seed, 0x9E37_79B9) + 11);
        let mut letters: Vec<char> = lock.chars().collect();
        for _ in 0..1 + random.below(3) {
            let at = random.below(letters.len());
            match random.below(3) {
                0 => drop(letters.remove(at)),
                1 => letters.insert(at, letters[random.below(letters.len())]),
                _ => letters.truncate(at.max(1)),
            }
        }
        let drawing = compiled(Some(&letters.iter().collect::<String>()));
        let (_, texts) = common::texts(&drawing.svg);
        let mut texts: Vec<_> = texts.into_iter().map(|text| text.content).collect();
        texts.sort();
        assert_eq!(texts, ["API", "Orders", "Shop", "Web", "calls", "writes"]);
    }
}

/// The message about a theme file made from the light one.
fn refused(name: &str, change: impl Fn(&str) -> String) -> String {
    let folder = std::env::temp_dir().join(format!("d6s-theme-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let light = std::fs::read_to_string("themes/light.toml").unwrap();
    std::fs::write(folder.join("theme.toml"), change(&light)).unwrap();
    let options = Options { theme: Some("theme.toml".to_owned()), ..Options::default() };
    let result = compile(SOURCE, &folder, &options);
    std::fs::remove_dir_all(&folder).unwrap();
    result.expect_err("the theme is refused").message
}

#[test]
fn a_theme_only_holds_colours_that_can_be_read() {
    let light = std::fs::read_to_string("themes/light.toml").unwrap();
    let keys: Vec<&str> =
        light.lines().filter_map(|line| line.split_once(" = \"").map(|(key, _)| key.trim())).collect();
    assert!(keys.len() > 15, "{keys:?}");
    let with = |key: &str, value: &str| {
        let line = |line: &str| {
            if line.starts_with(&format!("{key} ")) { format!("{key} = {value}") } else { line.to_owned() }
        };
        light.lines().map(line).collect::<Vec<_>>().join("\n")
    };
    for key in keys {
        for value in ["\"red\"", "\"#12345\"", "\"#+1+2+3\"", "'#000000\"/><script>'", "\"\""] {
            let message = refused(key, |_| with(key, value));
            assert!(message.contains(&format!("`{key}` is")), "{key} = {value}: {message}");
        }
        let without = |light: &str| {
            light.lines().filter(|line| !line.starts_with(&format!("{key} "))).collect::<Vec<_>>().join("\n")
        };
        if key == "blocked" {
            let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
            std::fs::write(folder.join("legacy.toml"), without(&light)).unwrap();
            let options = Options { theme: Some("legacy.toml".to_owned()), ..Options::default() };
            let board = "kanban \"T\"\ncolumn review { card a [state: blocked] }";
            let legacy = compile(board, folder, &options).unwrap();
            assert_eq!(legacy.svg, compile(board, folder, &Options::default()).unwrap().svg);
            assert!(refused(key, |_| with(key, "\"#CCCCCC\"")).contains("hard to read: `blocked`"));
        } else {
            assert!(refused(key, without).contains("missing field"), "{key}");
        }
    }
    assert!(refused("group", |light| light.replacen("groups = [", "groups = [\"blue\", ", 1)).contains("`groups` is"));
    assert!(refused("pale", |_| with("ink", "\"#CCCCCC\"")).contains("hard to read: `ink`"));
    assert!(refused("unknown", |light| format!("{light}\nshadow = \"#000000\"")).contains("unknown field `shadow`"));
    assert!(refused("list", |_| with("ink", "[\"#000000\"]")).contains("not valid"));
    assert!(refused("syntax", |light| format!("{light}\n[")).contains("not valid"));
}

#[test]
fn an_address_is_not_an_icon() {
    let source = r#"architecture "T"
service a [icon: "data:image/svg+xml;base64,\"/><script>"]"#;
    assert!(with_icon("address", LOGO, source).unwrap_err().message.contains("the value of `icon` is a word"));
}

#[test]
fn an_icon_stays_in_its_place() {
    let wide = LOGO.replace("</svg>", "<path fill=\"#00ffaa\" d=\"M10 0h30v10h-30z\"/></svg>");
    let svg = with_icon("wide", &wide, "aws \"T\"\nservice a [icon: \"logos/product.svg\"]").unwrap().svg;
    assert!(common::background(&svg).pixels().iter().all(|p| (p.red(), p.green(), p.blue()) != (0, 255, 170)));
}

/// A folder with an icon, and the drawing of a source next to it.
fn with_icon(name: &str, icon: &str, source: &str) -> d6s::Result<d6s::Compiled> {
    let folder = std::env::temp_dir().join(format!("d6s-icon-{}-{name}", std::process::id()));
    std::fs::create_dir_all(folder.join("logos")).unwrap();
    std::fs::write(folder.join("logos/product.svg"), icon).unwrap();
    let result = compile(source, &folder, &Options::default());
    std::fs::remove_dir_all(&folder).unwrap();
    result
}

const LOGO: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">
<style>.a{fill:#ff00aa}</style><rect class=\"a\" id=\"a\" width=\"10\" height=\"10\"/></svg>";

#[test]
fn an_icon_can_be_a_file() {
    // An element, a lane and a cell: whatever takes an icon takes a file.
    for source in [
        "architecture \"T\"\nservice a [icon: \"logos/product.svg\"]\nservice b\na -> b",
        "architecture \"T\" [delta]\nservice a [added, icon: \"logos/product.svg\"]\nservice b\na -> b [added]",
        "aws \"T\"\nservice a [icon: \"logos/product.svg\"]\nservice b [icon: aws/s3]\na -> b",
        "swimlane \"T\"\nlane l [icon: \"logos/product.svg\"] {\nstep a\nstep b\n}\na -> b",
        "matrix \"T\"\ncolumn c\nrow r\nr -> c [icon: \"logos/product.svg\"]",
    ] {
        let svg = with_icon("kinds", LOGO, source).unwrap_or_else(|error| panic!("{source}: {}", error.message)).svg;
        assert_eq!(svg.matches("<image ").count(), 1, "{source}");
        // Its style stays inside of it.
        assert!(!svg.contains("#ff00aa"), "{source}");
        let has_its_color =
            common::background(&svg).pixels().iter().any(|p| (p.red(), p.green(), p.blue()) == (255, 0, 170));
        assert!(has_its_color, "{source}");
        assert_eq!(svg, with_icon("windows", &LOGO.replace('\n', "\r\n"), source).unwrap().svg);
    }
}

#[test]
fn an_icon_that_cannot_be_drawn_is_refused_where_it_is_named() {
    let source = "architecture \"T\"\nservice a\nservice b [icon: \"logos/PATH\"]\na -> b";
    for (path, content, expected) in [
        ("other.svg", LOGO, "cannot read the icon `logos/other.svg`"),
        ("product.svg", "not a drawing", "the icon `logos/product.svg` is not a valid SVG"),
    ] {
        let error = with_icon("refused", content, &source.replace("PATH", path)).expect_err(path);
        assert!(error.message.contains(expected), "{}", error.message);
        assert_eq!(error.span.expect("the element is known").line, 3);
    }
}
