//! Physical tables. References end at individual column rows, including self-references.
use super::{
    Kind,
    boards::{self, Record},
};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::{BTreeMap, BTreeSet};

const INDEX: &[Choice] = &[Choice::names("columns", "first, second", "Ordered column identifiers")];
pub static KIND: Kind = Kind {
    name: "db-schema",
    help: "SQL tables, column constraints, indexes and column-level foreign keys",
    page: include_str!("../../docs/kinds/db-schema.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("table", "table users { ... }", "One physical table", &[], |b, s| {
                boards::column(b, s, "table", &["column", "index"], &[])
            }),
            own(
                "column",
                "column id [type: \"uuid\", key]",
                "A column with a global identifier and local SQL name",
                &[
                    Choice::text("type", "Declared SQL type"),
                    Choice::flag("key", "Primary key"),
                    Choice::flag("unique", "Unique constraint"),
                    Choice::flag("null", "Nullable column"),
                    Choice::name("ref", "id", "Referenced primary or unique column"),
                    Choice::flag("cascade", "Delete referencing rows when the parent is deleted"),
                ],
                |b, s| boards::record(b, s, "column", &["type"]),
            ),
            own("index", "index by-name [columns: name]", "A named index", INDEX, |b, s| {
                boards::record(b, s, "index", &["columns"])
            }),
        ]],
        link: None,
        finish: |b| {
            for child in ["column", "index"] {
                boards::validate(b, "table", child)?;
            }
            schema(&b.diagram).map(|_| ())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
struct Table<'a> {
    record: &'a Record,
    columns: Vec<&'a Record>,
    indexes: Vec<String>,
}
struct Schema<'a> {
    tables: Vec<Table<'a>>,
    links: Vec<(usize, usize)>,
}

fn schema(d: &Diagram) -> Result<Schema<'_>> {
    let mut tables = Vec::new();
    let mut links = Vec::new();
    let mut names = BTreeSet::new();
    for record in boards::named(d, "table") {
        let table = &d.nodes[record.id];
        if !names.insert(&table.title) {
            return Err(Diagnostic::at(table.span, "duplicate table name").help("qualify the name with its schema"));
        }
        let columns: Vec<_> = boards::children(d, record).filter(|r| r.word == "column").collect();
        if columns.is_empty() {
            return Err(Diagnostic::at(table.span, "a table needs a column").help("add a column with a SQL type"));
        }
        let mut physical = BTreeSet::new();
        let mut key = false;
        for r in &columns {
            let node = &d.nodes[r.id];
            if !physical.insert(&node.title) {
                return Err(Diagnostic::at(node.span, "duplicate column name")
                    .help("use distinct column names inside this table"));
            }
            if r.options.has("key") {
                if key || r.options.has("null") {
                    return Err(Diagnostic::at(node.span, "expected a single non-null primary key")
                        .help("use one primary key column per table"));
                }
                key = true;
            }
            if let Some(target) = boards::reference(d, r, "ref", "column")? {
                if target.id == r.id || !(target.options.has("key") || target.options.has("unique")) {
                    return Err(Diagnostic::at(
                        node.span,
                        "a foreign key must reference another primary or unique column",
                    )
                    .help("choose a key column"));
                }
                if !target.text("type").eq_ignore_ascii_case(&r.text("type")) {
                    return Err(Diagnostic::at(node.span, "foreign key types differ")
                        .help("use the same SQL type at both ends"));
                }
                links.push((r.id, target.id));
            } else if r.options.has("cascade") {
                return Err(
                    Diagnostic::at(node.span, "cascade needs a foreign key").help("declare a reference with `ref`")
                );
            }
        }
        let mut indexes = Vec::new();
        let mut index_names = BTreeSet::new();
        for index in boards::children(d, record).filter(|r| r.word == "index") {
            let node = &d.nodes[index.id];
            if !index_names.insert(&node.title) {
                return Err(Diagnostic::at(node.span, "duplicate index name").help("name each index separately"));
            }
            let mut fields = Vec::new();
            for (name, span) in index.options.names("columns", INDEX) {
                let field = columns.iter().find(|r| d.nodes[r.id].name == name).ok_or_else(|| {
                    Diagnostic::at(span, "index columns must belong to this table")
                        .help("use a local column identifier")
                })?;
                let title = d.nodes[field.id].title.as_str();
                if fields.contains(&title) {
                    return Err(Diagnostic::at(span, "repeated index column").help("name each column once"));
                }
                fields.push(title);
            }
            indexes.push(format!("{} ({})", d.nodes[index.id].title, fields.join(", ")));
        }
        tables.push(Table { record, columns, indexes });
    }
    Ok(Schema { tables, links })
}

fn constraints(r: &Record) -> String {
    [("key", "PK"), ("unique", "UQ"), ("ref", "FK"), ("cascade", "CASCADE"), ("null", "NULL")]
        .into_iter()
        .filter_map(|(k, text)| r.options.has(k).then_some(text))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let Schema { tables, links } = schema(d)?;
    let mut name = 94.0_f64;
    let mut sql = 94.0_f64;
    let mut flags = 66.0_f64;
    let mut w = 0.0_f64;
    let mut owner = vec![0; d.nodes.len()];
    let mut degree = vec![0usize; d.nodes.len()];
    for &(i, j) in &links {
        degree[i] += 1;
        degree[j] += 1;
    }
    const PORT_STEP: f64 = 36.0;
    let row = degree.iter().max().copied().unwrap_or(0).saturating_sub(1) as f64 * PORT_STEP + 46.0;
    for (i, table) in tables.iter().enumerate() {
        w = w.max(f.width(&d.nodes[table.record.id].title, NAME) + 52.0).max(f.widest(&table.indexes, LABEL) + 52.0);
        for r in &table.columns {
            owner[r.id] = i % 2;
            name = name.max(f.width(&d.nodes[r.id].title, LABEL));
            sql = sql.max(f.width(&r.text("type"), LABEL));
            flags = flags.max(f.width(&constraints(r), LABEL));
        }
    }
    w = w.max(name + sql + flags + 106.0);
    let mut spaces = [0.0_f64; 3];
    for &(i, j) in &links {
        spaces[owner[i] + owner[j]] += 26.0;
    }
    for size in &mut spaces {
        if *size > 0.0 {
            *size += 62.0;
        }
    }
    let two = tables.len() > 1;
    if two {
        spaces[1] = spaces[1].max(64.0);
    }
    let content = spaces.iter().sum::<f64>() + if two { 2.0 * w } else { w };
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, content);
    let left = (width - content) / 2.0 + spaces[0];
    let x = |col: usize| left + col as f64 * (w + spaces[1]);
    let mut y = [top; 2];
    let mut ports = BTreeMap::new();
    for (i, table) in tables.iter().enumerate() {
        let side = i % 2;
        let origin = x(side);
        let start = y[side];
        let h = 72.0
            + row * table.columns.len() as f64
            + if table.indexes.is_empty() { 10.0 } else { 64.0 + 30.0 * table.indexes.len() as f64 };
        c.rect(Rect::new(origin, start, w, h), 10.0, &t.surface, Some((&t.outline, 1.8)));
        c.rect(Rect::new(origin + 1.0, start + 1.0, w - 2.0, 58.0), 9.0, &t.shape, None);
        c.text(&d.nodes[table.record.id].title, Point::new(origin + 22.0, start + 38.0), NAME, &t.ink, Anchor::Start);
        let mut cursor = start + 68.0;
        for r in &table.columns {
            let at = cursor + row / 2.0;
            ports.insert(r.id, at);
            c.text(&d.nodes[r.id].title, Point::new(origin + 22.0, at + 6.0), LABEL, &t.ink, Anchor::Start);
            c.text(&r.text("type"), Point::new(origin + name + 48.0, at + 6.0), LABEL, &t.secondary, Anchor::Start);
            c.text(
                &constraints(r),
                Point::new(origin + w - 22.0, at + 6.0),
                LABEL,
                if r.options.has("cascade") { &t.accent } else { &t.secondary },
                Anchor::End,
            );
            cursor += row;
        }
        if !table.indexes.is_empty() {
            c.gap(Point::new(origin, cursor + 6.0), Point::new(origin + w, cursor + 6.0), &t.frame, 1.5);
            c.text(d.language.words().indexes, Point::new(origin + 22.0, cursor + 38.0), LABEL, &t.ink, Anchor::Start);
            c.lines(&table.indexes, Point::new(origin + 22.0, cursor + 68.0), LABEL, &t.secondary, Anchor::Start);
        }
        y[side] += h + 42.0;
    }
    let mut lanes = [left - 42.0, left + w + 44.0, x(1) + w + 42.0];
    let mut taken = vec![0; d.nodes.len()];
    let mut routes = Vec::new();
    let mut inner = Vec::new();
    for (i, j) in links {
        let side = owner[i] + owner[j];
        let lane = lanes[side];
        lanes[side] += if side == 0 { -26.0 } else { 26.0 };
        let mut port = |id: usize| {
            let x = x(owner[id]) + if lane > x(owner[id]) { w } else { 0.0 };
            let y = ports[&id] + (taken[id] as f64 - (degree[id] - 1) as f64 / 2.0) * PORT_STEP;
            taken[id] += 1;
            Point::new(x, y)
        };
        let ends = [port(i), port(j)];
        if side == 1 {
            for (end, point) in ends.iter().enumerate() {
                inner.push((point.y, routes.len(), end));
            }
        }
        routes.push((i, lane, ends));
    }
    // Ports on one bank start 36 px apart. A conflict within 12 px
    // can therefore involve just one port on each bank.
    inner.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| routes[a.1].2[a.2].x.total_cmp(&routes[b.1].2[b.2].x)));
    for pair in inner.windows(2) {
        let (y, a, i) = pair[0];
        let (z, b, j) = pair[1];
        if z - y < 12.0 {
            let mid = (y + z) / 2.0;
            let offset = if a == b { 0.0 } else { 6.0 };
            routes[a].2[i].y = mid - offset;
            routes[b].2[j].y = mid + offset;
        }
    }
    for (i, lane, [a, b]) in routes {
        let path = if a.y == b.y { vec![a, b] } else { vec![a, Point::new(lane, a.y), Point::new(lane, b.y), b] };
        let ink = if d.records[i].options.has("cascade") { &t.accent } else { &t.link };
        c.link_in(&Link::angular(&path, 10.0, false, false), ink, 2.6);
    }
    Ok(c.finish(d, Size { width, height: y[0].max(y[1]) - 42.0 + MARGIN }))
}
