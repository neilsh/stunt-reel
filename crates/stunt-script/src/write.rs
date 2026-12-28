//! A script as TOML text.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::model::{Actor, Camera, Caption, Explosion, Gun, PathRow, Scene, Script};
use crate::time::{Heading, Time, Value};

/// The longest line rows may share.
const ROWS: usize = 100;
/// A camera or an actor no longer than this is written as one inline table.
const INLINE: usize = 130;

/// `v` with at most two decimals and no trailing zeros.
pub(crate) fn number(v: f64) -> String {
    if v.is_nan() {
        return "nan".to_owned();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_owned()
}

fn string(text: &str) -> String {
    toml::Value::String(text.to_owned()).to_string()
}

fn key(name: &str) -> String {
    let bare = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if !name.is_empty() && name.chars().all(bare) {
        name.to_owned()
    } else {
        string(name)
    }
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(", "))
}

fn point(p: &[f64]) -> String {
    list(p.iter().map(|&v| number(v)))
}

fn inline(pairs: &[(String, String)]) -> String {
    let fields: Vec<String> = pairs.iter().map(|(k, v)| format!("{k} = {v}")).collect();
    format!("{{ {} }}", fields.join(", "))
}

fn time(t: &Time) -> String {
    match t {
        Time::Seconds(v) => number(*v),
        Time::Mark(mark) => string(mark),
    }
}

/// `items` on one line, or one to a line when `head` and they would pass [`ROWS`].
fn rows(head: &str, items: &[String]) -> String {
    let one = list(items.iter().cloned());
    if head.len() + one.len() <= ROWS || items.len() < 2 {
        return one;
    }
    let mut out = "[\n".to_owned();
    for item in items {
        let _ = writeln!(out, "  {item},");
    }
    out.push(']');
    out
}

fn value(head: &str, v: &Value) -> String {
    match v {
        Value::Constant(v) => number(*v),
        Value::Rows(values) => {
            let items: Vec<String> = values
                .iter()
                .map(|(t, v)| list([time(t), number(*v)]))
                .collect();
            rows(head, &items)
        }
    }
}

/// One `key = value` of a table, its rows broken as needed.
struct Fields(Vec<(String, String)>);

impl Fields {
    fn push(&mut self, name: &str, text: String) {
        self.0.push((name.to_owned(), text));
    }

    fn optional(&mut self, name: &str, text: Option<String>) {
        if let Some(text) = text {
            self.push(name, text);
        }
    }

    fn value(&mut self, name: &str, v: Option<&Value>) {
        self.optional(name, v.map(|v| value(&format!("{name} = "), v)));
    }

    fn rows(&mut self, name: &str, items: &[String]) {
        if !items.is_empty() {
            self.push(name, rows(&format!("{name} = "), items));
        }
    }

    fn write(&self, out: &mut String) {
        for (name, text) in &self.0 {
            let _ = writeln!(out, "{name} = {text}");
        }
    }
}

/// What cameras and actors share.
struct Item<'a> {
    at: Option<[f64; 3]>,
    path: Option<&'a [PathRow]>,
    on: Option<&'a str>,
    follow: Option<&'a str>,
    offsets: [(&'static str, Option<f64>); 3],
    origin: Option<&'a str>,
    heading: Option<&'a Heading>,
    pitch: Option<&'a Value>,
    bank: Option<&'a Value>,
}

impl Item<'_> {
    fn fields(&self) -> Fields {
        let mut f = Fields(Vec::new());
        f.optional("on", self.on.map(string));
        f.optional("follow", self.follow.map(string));
        for (name, v) in self.offsets {
            f.optional(name, v.map(number));
        }
        f.optional("at", self.at.map(|p| point(&p)));
        if let Some(path) = self.path {
            let items: Vec<String> = path
                .iter()
                .map(|row| {
                    let [e, n, u] = row.at.map(number);
                    list([time(&row.t), e, n, u])
                })
                .collect();
            f.push("path", rows("path = ", &items));
        }
        f.optional("origin", self.origin.map(string));
        match self.heading {
            Some(Heading::Path) => f.push("heading", string("path")),
            Some(Heading::Value(v)) => f.value("heading", Some(v)),
            None => {}
        }
        f.value("pitch", self.pitch);
        f.value("bank", self.bank);
        f
    }
}

fn actor(a: &Actor) -> Fields {
    let mut f = Item {
        at: a.at,
        path: a.path.as_deref(),
        on: a.on.as_deref(),
        follow: a.follow.as_deref(),
        offsets: [("right", a.right), ("ahead", a.ahead), ("up", a.up)],
        origin: a.origin.as_deref(),
        heading: a.heading.as_ref(),
        pitch: a.pitch.as_ref(),
        bank: a.bank.as_ref(),
    }
    .fields();
    f.optional("enter", a.enter.as_ref().map(time));
    f.optional("leave", a.leave.as_ref().map(time));
    f
}

fn camera(c: &Camera) -> Fields {
    let mut f = Item {
        at: c.at,
        path: c.path.as_deref(),
        on: c.on.as_deref(),
        follow: c.follow.as_deref(),
        offsets: [("right", c.right), ("ahead", c.ahead), ("up", c.up)],
        origin: c.origin.as_deref(),
        heading: c.heading.as_ref(),
        pitch: c.pitch.as_ref(),
        bank: c.bank.as_ref(),
    }
    .fields();
    f.optional("watch", c.watch.as_deref().map(string));
    f.value("zoom", c.zoom.as_ref());
    f.optional("inside", c.inside.map(|b| b.to_string()));
    f
}

/// The `[scenes.<scene>.<group>]` table: short items inline, long ones in tables of their own.
fn items(out: &mut String, scene: &str, group: &str, items: &BTreeMap<String, Fields>) {
    if items.is_empty() {
        return;
    }
    let mut short = String::new();
    let mut long = String::new();
    for (name, fields) in items {
        let line = format!("{} = {}", key(name), inline(&fields.0));
        if line.len() < INLINE && !line.contains('\n') {
            let _ = writeln!(short, "{line}");
        } else {
            let _ = writeln!(long, "\n[scenes.{scene}.{group}.{}]", key(name));
            fields.write(&mut long);
        }
    }
    if !short.is_empty() {
        let _ = write!(out, "\n[scenes.{scene}.{group}]\n{short}");
    }
    out.push_str(&long);
}

fn gun(g: &Gun) -> String {
    inline(&[
        ("from".to_owned(), string(&g.from)),
        ("start".to_owned(), time(&g.start)),
        ("stop".to_owned(), time(&g.stop)),
        ("per_second".to_owned(), number(g.per_second)),
    ])
}

fn explosion(e: &Explosion) -> String {
    let mut f = Fields(Vec::new());
    f.push("t", time(&e.t));
    f.push("size", e.size.to_string());
    f.optional("at", e.at.map(|p| point(&p)));
    f.optional("on", e.on.as_deref().map(string));
    f.optional("origin", e.origin.as_deref().map(string));
    inline(&f.0)
}

fn caption(c: &Caption) -> String {
    list(std::iter::once(time(&c.t)).chain(c.lines.iter().map(|l| string(l))))
}

fn scene(out: &mut String, name: &str, s: &Scene) {
    let _ = writeln!(out, "[scenes.{name}]");
    let mut f = Fields(Vec::new());
    f.push("length", number(s.length));
    f.optional("origin", s.origin.as_deref().map(string));
    if !s.marks.is_empty() {
        let marks: Vec<(String, String)> =
            s.marks.iter().map(|(n, &t)| (key(n), number(t))).collect();
        f.push("marks", inline(&marks));
    }
    let pair = |(t, name): &(Time, String)| list([time(t), string(name)]);
    f.push(
        "cuts",
        rows("cuts = ", &s.cuts.iter().map(pair).collect::<Vec<_>>()),
    );
    f.rows("guns", &s.guns.iter().map(gun).collect::<Vec<_>>());
    f.rows(
        "explosions",
        &s.explosions.iter().map(explosion).collect::<Vec<_>>(),
    );
    f.rows("sounds", &s.sounds.iter().map(pair).collect::<Vec<_>>());
    f.rows(
        "captions",
        &s.captions.iter().map(caption).collect::<Vec<_>>(),
    );
    f.value("brightness", s.brightness.as_ref());
    f.value("colour", s.colour.as_ref());
    f.value("sun", s.sun.as_ref());
    f.value("gear", s.gear.as_ref());
    f.value("spin", s.spin.as_ref());
    f.write(out);
    let cameras = s
        .cameras
        .iter()
        .map(|(n, c)| (n.clone(), camera(c)))
        .collect();
    items(out, name, "cameras", &cameras);
    let actors = s
        .actors
        .iter()
        .map(|(n, a)| (n.clone(), actor(a)))
        .collect();
    items(out, name, "actors", &actors);
}

/// `script` as TOML, its scenes as they play, each after its comment lines in `notes`.
#[must_use]
pub fn to_toml(script: &Script, notes: &BTreeMap<String, Vec<String>>) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "format_version = {}", script.format_version);
    let _ = writeln!(out, "title = {}", string(&script.title));
    let _ = writeln!(
        out,
        "order = {}",
        rows(
            "order = ",
            &script.order.iter().map(|s| string(s)).collect::<Vec<_>>()
        )
    );
    if !script.places.is_empty() {
        out.push_str("\n[places]\n");
        for (name, p) in &script.places {
            let _ = writeln!(out, "{} = {}", key(name), point(p));
        }
    }
    if !script.cast.is_empty() {
        out.push_str("\n[cast]\n");
        for (name, model) in &script.cast {
            let _ = writeln!(out, "{} = {}", key(name), string(model));
        }
    }
    if !script.sounds.is_empty() {
        out.push_str("\n[sounds]\n");
        for (name, s) in &script.sounds {
            let mut f = Fields(Vec::new());
            f.push("sample", string(&s.sample));
            f.optional("gain", s.gain.map(number));
            f.optional("channel", s.channel.map(|c| c.to_string()));
            f.optional("loop", s.looping.map(|b| b.to_string()));
            let _ = writeln!(out, "{} = {}", key(name), inline(&f.0));
        }
    }
    let mut written = BTreeSet::new();
    for name in script.order.iter().chain(script.scenes.keys()) {
        let Some(s) = script.scenes.get(name) else {
            continue;
        };
        if !written.insert(name) {
            continue;
        }
        out.push('\n');
        for line in notes.get(name).into_iter().flatten() {
            let line: String = line.chars().filter(|c| !c.is_control()).collect();
            let _ = writeln!(out, "# {line}");
        }
        scene(&mut out, &key(name), s);
    }
    out
}
