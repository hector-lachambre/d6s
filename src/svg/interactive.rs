//! Each SVG anchor points to its own fragment. The URL holds the selection, and CSS
//! matches its immediate neighbours. Only compiler-generated keys enter selectors.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::{Anchor, Canvas, MARGIN, escape, num};
use crate::geometry::{Point, Rect, Size};
use crate::model::{Diagram, Endpoint, Node};
use crate::text::{NAME, Style};

#[derive(Default)]
pub(super) struct Interactions {
    visible: BTreeMap<String, BTreeSet<String>>,
}

impl Interactions {
    fn connect(&mut self, a: &str, b: &str) {
        self.visible.entry(a.into()).or_default().insert(b.into());
        self.visible.entry(b.into()).or_default().insert(a.into());
    }

    pub(super) fn styles(&self, out: &mut String, accent: &str) {
        let _ = writeln!(out, ":root {{ --accent: {accent} }}");
        out.push_str(include_str!("interactive.css"));
        for (key, neighbours) in &self.visible {
            let mut shown = format!(".{key}");
            for other in neighbours {
                let _ = write!(shown, ",.{other}");
            }
            // A pinned selection takes precedence over a pointer moving across the diagram.
            let _ = writeln!(out, ":root:has(> .{key}:target) > :is({shown}),");
            let _ = writeln!(
                out,
                ":root:not(:has(> .pick:target)):has(> .{key}:is(:hover,:focus-visible)) > :is({shown}) {{ opacity:1 }}"
            );
        }
    }
}

fn key(endpoint: Endpoint) -> String {
    match endpoint {
        Endpoint::Node(i) => format!("n{i}"),
        Endpoint::Group(i) => format!("g{i}"),
    }
}

fn title(d: &Diagram, endpoint: Endpoint) -> &str {
    match endpoint {
        Endpoint::Node(i) => {
            let node = &d.nodes[i];
            if node.title.is_empty() { &node.name } else { &node.title }
        }
        Endpoint::Group(i) => &d.groups[i].title,
    }
}

impl Canvas<'_> {
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.interactions = enabled.then(Interactions::default);
        self
    }

    /// Place the keyboard-accessible reset in the existing bottom margin. The
    /// background is a second, pointer-only link to the same empty fragment.
    pub(super) fn clear_selection(&mut self, size: Size, label: &str) {
        let style = Style { size: 16.0, ..NAME };
        let width = self.fonts.width(label, style).ceil() + 46.0;
        let x = size.width - MARGIN - width;
        let y = size.height - MARGIN / 2.0;
        let _ = writeln!(
            self.body,
            r##"<a class="clear" href="#" aria-label="{}" transform="translate({} {})">"##,
            escape(label),
            num(x),
            num(y)
        );
        self.rect(Rect::new(0.0, -16.0, width, 32.0), 8.0, &self.theme.shape, None);
        self.path("M13 -5L23 5M13 5L23 -5", "none", Some((&self.theme.ink, 2.0)));
        self.text(label, Point::new(33.0, 5.5), style, &self.theme.ink, Anchor::Start);
        self.body.push_str("</a>\n");
    }

    fn anchor(&mut self, key: &str, label: &str, tooltip: Option<&str>, draw: impl FnOnce(&mut Self)) {
        let label = escape(label);
        let _ =
            writeln!(self.body, r##"<a class="pick {key}" id="d6s-{key}" href="#d6s-{key}" aria-label="{label}">"##);
        if let Some(text) = tooltip {
            let _ = writeln!(self.body, "<title>{}</title>", escape(text));
        }
        draw(self);
        self.body.push_str("</a>\n");
    }

    pub fn node(&mut self, id: usize, node: &Node, area: Rect, draw: impl FnOnce(&mut Self)) {
        let Some(map) = &mut self.interactions else { return draw(self) };
        let key = key(Endpoint::Node(id));
        map.visible.entry(key.clone()).or_default();
        let name = if node.title.is_empty() { &node.name } else { &node.title };
        self.anchor(&key, name, node.tooltip.as_deref().or(node.description.as_deref()), |canvas| {
            canvas.rect(area.inflate(4.0), 16.0, "transparent", None);
            draw(canvas);
        });
        if let Some(url) = &node.href {
            // A separate link lets a click on the node itself always select it.
            // The change badge already occupies the top right of a changed node.
            let y = if node.change.is_some() { area.bottom() - 3.0 } else { area.y + 3.0 };
            let (x, y) = (num(area.right() - 3.0), num(y));
            let (url, name) = (escape(url), escape(name));
            let (fill, ink) = (&self.theme.accent, &self.theme.on_accent);
            let _ = writeln!(
                self.body,
                r#"<a class="open {key}" href="{url}" target="_blank" rel="noopener noreferrer" aria-label="{name} ({url})"><title>{url}</title>
<g transform="translate({x} {y})"><circle r="14" fill="{fill}"/><path d="M-5 5L5 -5M-4 -5H5V4" stroke="{ink}" stroke-width="2.5" fill="none"/></g></a>"#
            );
        }
    }

    pub fn group_title(&mut self, id: usize, name: &str, draw: impl FnOnce(&mut Self)) {
        let Some(map) = &self.interactions else { return draw(self) };
        let key = key(Endpoint::Group(id));
        if map.visible.contains_key(&key) {
            self.anchor(&key, name, None, draw);
        } else {
            draw(self);
        }
    }

    /// All branches of a shared line belong to the same selectable path.
    pub fn edge(
        &mut self,
        id: usize,
        d: &Diagram,
        branches: impl IntoIterator<Item = (Endpoint, Endpoint)>,
        draw: impl FnOnce(&mut Self),
    ) {
        let Some(map) = &mut self.interactions else { return draw(self) };
        let edge = format!("e{id}");
        let mut labels = Vec::new();
        for (from, to) in branches {
            let (a, b) = (key(from), key(to));
            map.connect(&a, &b);
            map.connect(&a, &edge);
            map.connect(&b, &edge);
            labels.push(format!("{} → {}", title(d, from), title(d, to)));
        }
        self.anchor(&edge, &labels.join(", "), None, draw);
    }

    /// Labels are painted after the nodes. They select the same path without a second tab stop.
    pub fn edge_label(&mut self, id: usize, draw: impl FnOnce(&mut Self)) {
        if self.interactions.is_none() {
            return draw(self);
        }
        let start = self.body.len();
        let _ = writeln!(self.body, r##"<a class="pick e{id}" href="#d6s-e{id}" tabindex="-1">"##);
        let content = self.body.len();
        draw(self);
        if self.body.len() == content {
            self.body.truncate(start);
        } else {
            self.body.push_str("</a>\n");
        }
    }
}
