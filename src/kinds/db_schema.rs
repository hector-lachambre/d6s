//! Physical tables. References end at individual column rows, including self-references.
use std::collections::{BTreeMap, BTreeSet};

use super::Kind;
use super::shared::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, NodeId};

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
        finish: |b| boards::resolve(&mut b.diagram, Schema::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Schema {
    tables: Vec<Table>,
    references: Vec<Reference>,
}

struct Table {
    node: NodeId,
    columns: Vec<Column>,
    /// Each index as it is written: its name, then its columns.
    indexes: Vec<String>,
}

struct Column {
    node: NodeId,
    kind: String,
    constraints: String,
    cascades: bool,
}

/// A foreign key: its column, and the one it holds the value of.
struct Reference {
    from: NodeId,
    to: NodeId,
    cascades: bool,
}

impl Schema {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        for child in ["column", "index"] {
            records.check_nesting(diagram, "table", child)?;
        }
        let mut names = BTreeSet::new();
        let mut tables = Vec::new();
        let mut references = Vec::new();
        for record in records.named("table") {
            let node = &diagram.nodes[record.id];
            if !names.insert(&node.title) {
                return Err(Diagnostic::at(node.span, "duplicate table name").help("qualify the name with its schema"));
            }
            let (table, keys) = Table::read(diagram, records, record)?;
            tables.push(table);
            references.extend(keys);
        }
        Ok(Self { tables, references })
    }
}

impl Table {
    /// The table and its foreign keys.
    fn read(diagram: &Diagram, records: &Records, table: &Record) -> Result<(Self, Vec<Reference>)> {
        let span = diagram.nodes[table.id].span;
        let held = |word: &'static str| records.children(diagram, table).filter(move |record| record.word == word);
        let columns: Vec<_> = held("column").collect();
        if columns.is_empty() {
            return Err(Diagnostic::at(span, "a table needs a column").help("add a column with a SQL type"));
        }
        let mut names = BTreeSet::new();
        let mut has_key = false;
        let mut references = Vec::new();
        for column in &columns {
            let node = &diagram.nodes[column.id];
            if !names.insert(&node.title) {
                return Err(Diagnostic::at(node.span, "duplicate column name")
                    .help("use distinct column names inside this table"));
            }
            if column.options.has("key") && (has_key || column.options.has("null")) {
                return Err(Diagnostic::at(node.span, "expected a single non-null primary key")
                    .help("use one primary key column per table"));
            }
            has_key |= column.options.has("key");
            references.extend(Reference::read(diagram, records, column)?);
        }
        let mut names = BTreeSet::new();
        let mut indexes = Vec::new();
        for index in held("index") {
            let node = &diagram.nodes[index.id];
            if !names.insert(&node.title) {
                return Err(Diagnostic::at(node.span, "duplicate index name").help("name each index separately"));
            }
            indexes.push(format!("{} ({})", node.title, index_columns(diagram, index, &columns)?.join(", ")));
        }
        let columns = columns.into_iter().map(Column::read).collect();
        Ok((Self { node: table.id, columns, indexes }, references))
    }
}

/// The names of the columns of an index, in its order.
fn index_columns<'a>(diagram: &'a Diagram, index: &Record, columns: &[&Record]) -> Result<Vec<&'a str>> {
    let mut titles = Vec::new();
    for (name, span) in index.options.names("columns", INDEX) {
        let named = columns.iter().map(|column| &diagram.nodes[column.id]).find(|node| node.name == name);
        let column = named.ok_or_else(|| {
            Diagnostic::at(span, "index columns must belong to this table").help("use a local column identifier")
        })?;
        if titles.contains(&column.title.as_str()) {
            return Err(Diagnostic::at(span, "repeated index column").help("name each column once"));
        }
        titles.push(column.title.as_str());
    }
    Ok(titles)
}

impl Reference {
    fn read(diagram: &Diagram, records: &Records, column: &Record) -> Result<Option<Self>> {
        let span = diagram.nodes[column.id].span;
        let cascades = column.options.has("cascade");
        let Some(target) = records.reference(diagram, column, "ref", "column")? else {
            if cascades {
                return Err(Diagnostic::at(span, "cascade needs a foreign key").help("declare a reference with `ref`"));
            }
            return Ok(None);
        };
        if target.id == column.id || !(target.options.has("key") || target.options.has("unique")) {
            return Err(Diagnostic::at(span, "a foreign key must reference another primary or unique column")
                .help("choose a key column"));
        }
        if !target.text("type").eq_ignore_ascii_case(&column.text("type")) {
            return Err(Diagnostic::at(span, "foreign key types differ").help("use the same SQL type at both ends"));
        }
        Ok(Some(Self { from: column.id, to: target.id, cascades }))
    }
}

impl Column {
    fn read(record: &Record) -> Self {
        let signs = [("key", "PK"), ("unique", "UQ"), ("ref", "FK"), ("cascade", "CASCADE"), ("null", "NULL")];
        let written = signs.into_iter().filter(|(option, _)| record.options.has(option)).map(|(_, sign)| sign);
        Self {
            node: record.id,
            kind: record.text("type"),
            constraints: written.collect::<Vec<_>>().join(" · "),
            cascades: record.options.has("cascade"),
        }
    }
}

/// Between two references on the same side of a column.
const PORT_STEP: f64 = 36.0;
/// Two references that arrive closer than this between the tables would look like one.
const CLOSEST_PORTS: f64 = 12.0;
/// Between the vertical parts of two references.
const LANE_STEP: f64 = 26.0;
const LANES_PADDING: f64 = 62.0;
const NARROWEST_GAP: f64 = 64.0;
/// Between a table and its texts, and between the columns of texts.
const PADDING: f64 = 22.0;
const TEXT_GAP: f64 = 26.0;
/// From the top of a table to its first column.
const TITLE: f64 = 68.0;
const TABLE_GAP: f64 = 42.0;

/// Tables alternate between two banks. References run on the left of the first bank, between both or on the right of the
/// second one: the sum of the banks they join says where.
struct Banks {
    /// The bank of each column.
    bank: Vec<usize>,
    /// How many references touch each column.
    degree: Vec<usize>,
    /// Widths of the names of the columns, and of the whole table.
    name: f64,
    table: f64,
    /// Height of a column.
    row: f64,
    /// Room for the references: on the left, between the banks, on the right.
    spaces: [f64; 3],
}

impl Banks {
    fn new(diagram: &Diagram, schema: &Schema, fonts: &Fonts) -> Self {
        let mut bank = vec![0; diagram.nodes.len()];
        let mut degree = vec![0_usize; diagram.nodes.len()];
        let (mut name, mut kind, mut constraints, mut table) = (94.0_f64, 94.0_f64, 66.0_f64, 0.0_f64);
        for (i, content) in schema.tables.iter().enumerate() {
            let title = fonts.width(&diagram.nodes[content.node].title, NAME);
            table = table.max(title.max(fonts.widest(&content.indexes, LABEL)) + 52.0);
            for column in &content.columns {
                bank[column.node] = i % 2;
                name = name.max(fonts.width(&diagram.nodes[column.node].title, LABEL));
                kind = kind.max(fonts.width(&column.kind, LABEL));
                constraints = constraints.max(fonts.width(&column.constraints, LABEL));
            }
        }
        let mut spaces = [0.0_f64; 3];
        for reference in &schema.references {
            degree[reference.from] += 1;
            degree[reference.to] += 1;
            spaces[bank[reference.from] + bank[reference.to]] += LANE_STEP;
        }
        for space in spaces.iter_mut().filter(|space| **space > 0.0) {
            *space += LANES_PADDING;
        }
        if schema.tables.len() > 1 {
            spaces[1] = spaces[1].max(NARROWEST_GAP);
        }
        let busiest = degree.iter().max().copied().unwrap_or(0);
        Self {
            bank,
            degree,
            name,
            table: table.max(name + kind + constraints + 106.0),
            row: busiest.saturating_sub(1) as f64 * PORT_STEP + 46.0,
            spaces,
        }
    }

    fn width(&self, tables: usize) -> f64 {
        self.spaces.iter().sum::<f64>() + self.table * tables.min(2) as f64
    }

    fn height(&self, table: &Table) -> f64 {
        let indexes = if table.indexes.is_empty() { 10.0 } else { 64.0 + 30.0 * table.indexes.len() as f64 };
        TITLE + 4.0 + self.row * table.columns.len() as f64 + indexes
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let schema: &Schema = diagram.content.get();
    let banks = Banks::new(diagram, schema, fonts);
    let content = banks.width(schema.tables.len());
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, content);
    let first = (width - content) / 2.0 + banks.spaces[0];
    let lefts = [first, first + banks.table + banks.spaces[1]];
    let mut bottoms = [top; 2];
    // The middle of each column.
    let mut middles = BTreeMap::new();
    for (i, table) in schema.tables.iter().enumerate() {
        let bank = i % 2;
        let area = Rect::new(lefts[bank], bottoms[bank], banks.table, banks.height(table));
        for (rank, column) in table.columns.iter().enumerate() {
            middles.insert(column.node, area.y + TITLE + (rank as f64 + 0.5) * banks.row);
        }
        draw_table(&mut canvas, diagram, table, area, &banks);
        bottoms[bank] += area.height + TABLE_GAP;
    }
    for route in routes(schema, &banks, lefts, &middles) {
        let ink = if route.cascades { &theme.accent } else { &theme.link };
        canvas.link_in(&Link::angular(&route.points(), 10.0, false, false), ink, 2.6);
    }
    let height = bottoms[0].max(bottoms[1]) - TABLE_GAP + MARGIN;
    Ok(canvas.finish(diagram, Size { width, height }))
}

fn draw_table(canvas: &mut Canvas, diagram: &Diagram, table: &Table, area: Rect, banks: &Banks) {
    let theme = canvas.theme;
    let left = area.x + PADDING;
    canvas.rect(area, 10.0, &theme.surface, Some((&theme.outline, 1.8)));
    canvas.rect(Rect::new(area.x + 1.0, area.y + 1.0, area.width - 2.0, 58.0), 9.0, &theme.shape, None);
    let title = &diagram.nodes[table.node].title;
    canvas.text(title, Point::new(left, area.y + 38.0), NAME, &theme.ink, Anchor::Start);
    for (rank, column) in table.columns.iter().enumerate() {
        let y = area.y + TITLE + (rank as f64 + 0.5) * banks.row + LABEL.drop();
        let name = &diagram.nodes[column.node].title;
        canvas.text(name, Point::new(left, y), LABEL, &theme.ink, Anchor::Start);
        let kind = Point::new(left + banks.name + TEXT_GAP, y);
        canvas.text(&column.kind, kind, LABEL, &theme.secondary, Anchor::Start);
        let ink = if column.cascades { &theme.accent } else { &theme.secondary };
        canvas.text(&column.constraints, Point::new(area.right() - PADDING, y), LABEL, ink, Anchor::End);
    }
    if !table.indexes.is_empty() {
        let top = area.y + TITLE + table.columns.len() as f64 * banks.row;
        canvas.gap(Point::new(area.x, top + 6.0), Point::new(area.right(), top + 6.0), &theme.frame, 1.5);
        let title = diagram.language.words().indexes;
        canvas.text(title, Point::new(left, top + 38.0), LABEL, &theme.ink, Anchor::Start);
        canvas.lines(&table.indexes, Point::new(left, top + 68.0), LABEL, &theme.secondary, Anchor::Start);
    }
}

/// The way of a reference: its two ends, and the vertical line that joins them.
struct Route {
    ends: [Point; 2],
    lane: f64,
    cascades: bool,
}

impl Route {
    fn points(&self) -> Vec<Point> {
        let [from, to] = self.ends;
        if from.y == to.y {
            return vec![from, to];
        }
        vec![from, Point::new(self.lane, from.y), Point::new(self.lane, to.y), to]
    }
}

fn routes(schema: &Schema, banks: &Banks, lefts: [f64; 2], middles: &BTreeMap<NodeId, f64>) -> Vec<Route> {
    // The next free line on the left of both banks, between them and on their right.
    let mut lanes = [lefts[0] - 42.0, lefts[0] + banks.table + 44.0, lefts[1] + banks.table + 42.0];
    let mut taken = vec![0; banks.degree.len()];
    let mut routes = Vec::new();
    let mut between = Vec::new();
    for (rank, reference) in schema.references.iter().enumerate() {
        let side = banks.bank[reference.from] + banks.bank[reference.to];
        let lane = lanes[side];
        lanes[side] += if side == 0 { -LANE_STEP } else { LANE_STEP };
        let ends = [reference.from, reference.to].map(|column| {
            let left = lefts[banks.bank[column]];
            let x = if lane > left { left + banks.table } else { left };
            let port = taken[column] as f64 - (banks.degree[column] - 1) as f64 / 2.0;
            taken[column] += 1;
            Point::new(x, middles[&column] + port * PORT_STEP)
        });
        if side == 1 {
            between.extend([(rank, 0), (rank, 1)]);
        }
        routes.push(Route { ends, lane, cascades: reference.cascades });
    }
    separate(&mut routes, between);
    routes
}

/// Moves apart the ends that face each other between the banks. The ports of a bank are far from each other, so a conflict
/// involves a single port on each side.
fn separate(routes: &mut [Route], mut ends: Vec<(usize, usize)>) {
    let at = |routes: &[Route], (route, end): (usize, usize)| routes[route].ends[end];
    ends.sort_by(|&a, &b| {
        let (a, b) = (at(routes, a), at(routes, b));
        a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x))
    });
    let heights: Vec<_> = ends.iter().map(|&end| at(routes, end).y).collect();
    for (pair, heights) in ends.windows(2).zip(heights.windows(2)) {
        if heights[1] - heights[0] < CLOSEST_PORTS {
            let middle = (heights[0] + heights[1]) / 2.0;
            // Both ends of the same reference meet on a straight line.
            let offset = if pair[0].0 == pair[1].0 { 0.0 } else { CLOSEST_PORTS / 2.0 };
            routes[pair[0].0].ends[pair[0].1].y = middle - offset;
            routes[pair[1].0].ends[pair[1].1].y = middle + offset;
        }
    }
}
