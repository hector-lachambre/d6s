//! What an AWS diagram promises to its reader: true frames, short distances, and labels written once.

mod common;

use std::fmt::Write;

use common::{Random, drawn, texts, unreadable};

/// The frames of the regions, as left, top, right and bottom.
fn regions(svg: &str) -> Vec<[f64; 4]> {
    let frames = svg.lines().filter(|line| line.starts_with("<rect x=") && line.contains("stroke-dasharray=\"3 6\""));
    let value = |line: &str, name: &str| -> f64 {
        line.split(&format!(" {name}=\"")).nth(1).unwrap().split('"').next().unwrap().parse().unwrap()
    };
    frames
        .map(|line| {
            let (x, y) = (value(line, "x"), value(line, "y"));
            [x, y, x + value(line, "width"), y + value(line, "height")]
        })
        .collect()
}

fn draw(source: &str) -> String {
    drawn(source).unwrap_or_else(|error| panic!("{error}\n{source}"))
}

/// Two or three regions with links in every direction.
fn random_regions(seed: u64) -> (String, usize) {
    let random = &mut Random(seed.wrapping_mul(0x9E37_79B9) + 5);
    let (count, mut nodes) = (2 + random.below(2), 0);
    let mut source = format!("aws \"Random {seed}\"\nperson user \"Users\"\n");
    for region in 0..count {
        let _ = writeln!(source, "region r{region} \"Region {region}\" {{");
        for _ in 0..1 + random.below(4) {
            let title = random.pick(&["API", "Order service", "Identity provider"]);
            let _ = writeln!(source, "  service n{nodes} \"{title}\" [icon: aws/lambda]");
            nodes += 1;
        }
        source.push_str("}\n");
    }
    source.push_str("user -> n0\n");
    let links: std::collections::BTreeSet<_> =
        (1..nodes).map(|node| (random.below(node), node)).chain([(nodes - 1, 0)]).filter(|(a, b)| a != b).collect();
    for (a, b) in links {
        let _ = writeln!(source, "n{a} -> n{b}{}", random.pick(&["", " \"reads\"", " \"writes\""]));
    }
    (source, count)
}

#[test]
fn the_frames_of_two_groups_never_overlap() {
    for seed in 0..16 {
        let (source, count) = random_regions(seed);
        let svg = draw(&source);
        let frames = regions(&svg);
        assert_eq!(frames.len(), count, "seed {seed}");
        for (at, a) in frames.iter().enumerate() {
            for b in &frames[at + 1..] {
                let is_apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
                assert!(is_apart, "seed {seed}: {a:?} and {b:?} overlap\n{source}");
            }
        }
        assert_eq!(unreadable(&svg, false), Vec::<String>::new(), "seed {seed}\n{source}");
    }
}

/// Two packages behind one link that splits right before them.
const PACKAGES: &str = "aws \"Packages\"
region paris \"Region eu-west-3\" {
  service runner \"Runner\" [icon: aws/fargate]
}
region dublin \"Region eu-west-1\" {
  service images \"Images\" [icon: aws/ecr]
  service packages \"Packages\" [icon: aws/codeartifact]
}
runner -> images \"pulls\"
runner -> packages \"LABEL\"
grid {
  .      . images
  runner . packages
}
";

fn count(svg: &str, text: &str) -> usize {
    texts(svg).1.iter().filter(|own| own.content == text).count()
}

#[test]
fn links_that_say_the_same_thing_share_their_label() {
    assert_eq!(count(&draw(&PACKAGES.replace("LABEL", "pulls")), "pulls"), 1);
    let svg = draw(&PACKAGES.replace("LABEL", "publishes"));
    assert_eq!((count(&svg, "pulls"), count(&svg, "publishes")), (1, 1));
}

/// The text of an element far away on the grid does not push the others apart.
#[test]
fn a_wide_row_does_not_stretch_the_others() {
    let source = |title: &str| {
        format!(
            "aws \"T\"\nservice a \"A\" [icon: aws/lambda]\nservice b \"B\" [icon: aws/s3]\n\
             service c \"C\" [icon: aws/sqs]\nservice d \"{title}\" [icon: aws/sns]\na -> b\na -> c\nc -> d\n\
             grid {{\n  a b\n  c d\n}}\n"
        )
    };
    let gap = |svg: &str| {
        let texts = texts(svg).1;
        let left = |name: &str| texts.iter().find(|own| own.content == name).unwrap().area.left();
        left("B") - left("A")
    };
    assert!(gap(&draw(&source("Notification of every order"))) < 260.0);
}
