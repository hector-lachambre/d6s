//! Sources as they are while someone writes them: cut, repeated, out of order, with empty texts. The compiler answers, and
//! never panics.

mod common;

use std::path::Path;

use common::Random;
use d6s::diagnostic::Severity;
use d6s::editor::{Position, complete, occurrences, symbols};
use d6s::{Diagnostic, Options, check, compile, diff};

fn examples() -> Vec<String> {
    let files = std::fs::read_dir("examples").unwrap().map(|entry| entry.unwrap().path());
    let mut sources: Vec<_> = files.filter(|path| path.extension().is_some_and(|e| e == "d6s")).collect();
    sources.sort();
    sources.into_iter().map(|path| std::fs::read_to_string(path).unwrap()).collect()
}

/// The source to copy of each kind and of each view.
fn starters() -> Vec<String> {
    let folders = ["docs/kinds", "docs/views"];
    let files = folders.iter().flat_map(|folder| std::fs::read_dir(folder).unwrap()).map(|entry| entry.unwrap().path());
    let mut pages: Vec<_> = files.filter(|path| !path.ends_with("README.md")).collect();
    pages.sort();
    let starter = |page: std::path::PathBuf| {
        let text = std::fs::read_to_string(&page).unwrap();
        let mut blocks = text.split("```").skip(1).step_by(2).map(|block| block.trim().to_owned());
        blocks.find(|block| check(block, Path::new(".")).is_empty()).unwrap_or_else(|| panic!("{}", page.display()))
    };
    pages.into_iter().map(starter).collect()
}

/// Draws the source, or says why not. No drawing is larger than what a viewer can open.
#[track_caller]
fn answer(source: &str) {
    match compile(source, Path::new("."), &Options::default()) {
        Err(error) => assert_placed(&error, source),
        Ok(drawing) => {
            let side = |name: &str| -> f64 {
                let value = drawing.svg.split_once(&format!(" {name}=\"")).unwrap().1;
                value.split_once('"').unwrap().0.parse().unwrap()
            };
            assert!(side("width").max(side("height")) < 100_000.0, "{source}");
        }
    }
}

/// Words, texts, numbers, signs and line breaks, in their order.
fn pieces(source: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        let is_word = |c: char| c.is_alphanumeric() || "_-/.:".contains(c);
        let length = match first {
            '"' => rest[1..].find('"').map_or(rest.len(), |end| end + 2),
            _ if is_word(first) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            _ => first.len_utf8(),
        };
        pieces.push(&rest[..length]);
        rest = &rest[length..];
    }
    pieces
}

/// One to four mistakes: a piece that is missing, written twice, moved, or taken from another diagram.
fn damaged(source: &str, other: &str, random: &mut Random) -> String {
    const STRAY: [&str; 18] = [
        "\"\"",
        "\" \"",
        "{",
        "}",
        "[",
        "]",
        "\"",
        ":",
        ",",
        "->",
        "--",
        "..",
        "\\",
        "é",
        "\u{1F600}",
        "0",
        "99999999999999999999",
        "\r\n",
    ];
    let mut pieces = pieces(source);
    let others = self::pieces(other);
    for _ in 0..1 + random.below(4) {
        let at = random.below(pieces.len());
        match random.below(6) {
            0 => drop(pieces.remove(at)),
            1 => pieces.insert(at, pieces[at]),
            2 => {
                let to = random.below(pieces.len());
                pieces.swap(at, to);
            }
            3 => pieces.insert(at, random.pick(&others)),
            4 => pieces[at] = random.pick(&STRAY),
            _ => pieces.truncate(at.max(1)),
        }
        if pieces.is_empty() {
            break;
        }
    }
    pieces.concat()
}

/// A place that the editor can underline: it exists in the source.
#[track_caller]
fn assert_placed(diagnostic: &Diagnostic, source: &str) {
    if let Some(span) = diagnostic.span {
        let line = source.split('\n').nth(span.line - 1);
        let length = line.unwrap_or_else(|| panic!("line {} of\n{source}", span.line)).chars().count();
        assert!((1..=length + 1).contains(&span.column), "{diagnostic:?}\n{source}");
    }
    assert!(!diagnostic.message.is_empty());
    diagnostic.render("damaged.d6s", source);
}

fn read(seeds: std::ops::Range<u64>) {
    let examples = examples();
    let mut refused = 0;
    let count = seeds.end - seeds.start;
    for seed in seeds {
        let random = &mut Random(seed.wrapping_mul(0x9E37_79B9) + 3);
        let example = &examples[random.below(examples.len())];
        let source = damaged(example, &examples[0], random);
        let found = check(&source, Path::new("."));
        found.iter().for_each(|diagnostic| assert_placed(diagnostic, &source));
        refused += u64::from(!found.is_empty());
        symbols(&source);
        let lines: Vec<&str> = source.split('\n').collect();
        for _ in 0..4 {
            let line = random.below(lines.len());
            let at = Position { line: line + 1, column: 1 + random.below(lines[line].chars().count() + 1) };
            let (start, _) = complete(&source, at);
            assert!((1..=at.column).contains(&start), "{at:?} {start}\n{source}");
            let names = occurrences(&source, at);
            assert!(names.is_empty() || names.iter().any(|name| name.span.line == at.line), "{at:?}\n{source}");
        }
    }
    assert!(refused > count / 2, "{refused} sources out of {count} are wrong enough to mean something");
}

#[test]
fn a_damaged_source_is_answered_0() {
    read(0..1500);
}

#[test]
fn a_damaged_source_is_answered_1() {
    read(1500..3000);
}

#[test]
fn a_source_can_stop_anywhere() {
    for source in examples() {
        let ends: Vec<usize> = source.char_indices().map(|(end, _)| end).step_by(7).collect();
        for end in ends {
            let written = &source[..end];
            check(written, Path::new(".")).iter().for_each(|diagnostic| assert_placed(diagnostic, written));
            let at = Position {
                line: written.matches('\n').count() + 1,
                column: written.rsplit('\n').next().unwrap().chars().count() + 1,
            };
            complete(written, at);
        }
    }
}

#[test]
fn damaged_versions_are_compared_or_refused() {
    let examples = examples();
    for seed in 0..600 {
        let random = &mut Random(u64::wrapping_mul(seed, 0x9E37_79B9) + 5);
        let example = &examples[random.below(examples.len())];
        let after = damaged(example, &examples[1], random);
        match diff(example, &after) {
            Ok(Some(difference)) => {
                let merged = check(&difference.source, Path::new("."));
                let refused = merged.iter().find(|found| found.severity == Severity::Error);
                assert!(refused.is_none(), "{refused:?}\n{after}\n{}", difference.source);
            }
            Ok(None) => {}
            Err((_, error)) => assert!(!error.message.is_empty()),
        }
    }
}

#[test]
fn blocks_have_a_limited_depth() {
    let deep = |open: &str, count: usize| format!("{}{}", format!("{open} {{\n").repeat(count), "}\n".repeat(count));
    for (header, open) in [("sequence \"T\"\nservice a\n", "opt \"x\""), ("architecture \"T\"\n", "group g")] {
        for count in [33, 40_000] {
            let source = format!("{header}{}", deep(open, count));
            let found = check(&source, Path::new("."));
            assert!(found[0].message.contains("inside 32 other blocks"), "{:?}", found[0]);
            assert_eq!(found[0].span.map(|span| span.line), Some(header.lines().count() + 33));
            symbols(&source);
        }
    }
}

/// An editor closes the quotes as soon as they are opened, so every text is empty for a moment.
fn empty_texts(part: usize) {
    for source in starters().iter().skip(part).step_by(PARTS) {
        let pieces = pieces(source);
        for at in (0..pieces.len()).filter(|&at| pieces[at].starts_with('"')) {
            for text in ["\"\"", "\" \""] {
                let mut pieces = pieces.clone();
                pieces[at] = text;
                answer(&pieces.concat());
            }
        }
    }
}

/// Each kind and each view, damaged then drawn: `check` stops before the composition.
fn draw_damaged(part: usize) {
    let starters = starters();
    for (index, source) in starters.iter().enumerate().skip(part).step_by(PARTS) {
        for seed in 0..12 {
            let random = &mut Random((index as u64 * 100 + seed).wrapping_mul(0x9E37_79B9) + 11);
            answer(&damaged(source, &starters[random.below(starters.len())], random));
        }
    }
}

const PARTS: usize = 4;

macro_rules! parts {
    ($($name:ident: $test:ident $part:expr),* $(,)?) => {
        $(#[test] fn $name() { $test($part); })*
    };
}

parts! {
    empty_texts_0: empty_texts 0,
    empty_texts_1: empty_texts 1,
    empty_texts_2: empty_texts 2,
    empty_texts_3: empty_texts 3,
    draw_damaged_0: draw_damaged 0,
    draw_damaged_1: draw_damaged 1,
    draw_damaged_2: draw_damaged 2,
    draw_damaged_3: draw_damaged 3,
}

#[test]
fn a_source_can_hold_its_first_line_only() {
    for source in starters() {
        answer(source.lines().next().unwrap());
    }
}

#[test]
fn a_blank_title_is_refused_where_it_is_written() {
    for (source, line, what) in [
        ("architecture \"\"\nservice a", 1, "the title of the diagram is empty"),
        ("architecture \"T\"\nservice a \" \"", 2, "the title of `a` is empty"),
        ("architecture \"T\"\ngroup g \"\" {\nservice a\n}", 2, "the title of `g` is empty"),
        ("entities \"T\"\nentity a \"\"", 2, "the title of `a` is empty"),
        ("quadrant \"T\"\naxis a [from: \"\", to: \"high\"]", 2, "this end of the axis has no name"),
        ("classes \"T\"", 0, "the diagram has no element"),
        ("entities \"T\"", 0, "the diagram has no element"),
    ] {
        let found = check(source, Path::new("."));
        assert_eq!(found[0].message, what, "{source}");
        assert_eq!(found[0].span.map_or(0, |span| span.line), line, "{source}");
    }
}

#[test]
fn what_no_page_can_show_is_refused() {
    let source = format!("architecture \"T\"\nservice a \"{}\"\nservice b\na -> b", "W".repeat(20_000));
    let error = compile(&source, Path::new("."), &Options::default()).unwrap_err();
    assert!(error.message.contains("too large") && error.span.is_some_and(|span| span.line == 2));
}
