//! Connect diagram elements to the selectable shapes in a drawing.

use crate::drawing::geometry::{Point, Rect};
use crate::drawing::svg::Canvas;
use crate::model::{Diagram, Endpoint, Node};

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
    pub fn node(&mut self, id: usize, node: &Node, area: Rect, draw: impl FnOnce(&mut Self)) {
        let Some(map) = self.interactions() else { return draw(self) };
        let key = key(Endpoint::Node(id));
        map.register(&key);
        let name = if node.title.is_empty() { &node.name } else { &node.title };
        self.anchor(&key, name, node.tooltip.as_deref().or(node.description.as_deref()), |canvas| {
            canvas.rect(area.inflate(4.0), 16.0, "transparent", None);
            draw(canvas);
        });
        if let Some(url) = &node.href {
            // A separate link lets a click on the node itself always select it.
            // The change badge already occupies the top right of a changed node.
            let y = if node.change.is_some() { area.bottom() - 3.0 } else { area.y + 3.0 };
            self.external_link(&key, name, url, Point::new(area.right() - 3.0, y));
        }
    }

    pub fn group_title(&mut self, id: usize, name: &str, draw: impl FnOnce(&mut Self)) {
        let Some(map) = self.interactions() else { return draw(self) };
        let key = key(Endpoint::Group(id));
        if map.contains(&key) {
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
        let Some(map) = self.interactions() else { return draw(self) };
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
}
