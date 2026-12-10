//! Normalising (ROADMAP_FD.md, Milestone 3, F10, F11): a functional dependency that keeps a relation
//! from the next normal form, cured in the ER diagram, one relation at a time.
//!
//! Three cures change the diagram:
//!
//! 1. **An entity type**, `X -> Y` with X not a key: X and Y become an entity type of their own (key X),
//!    linked to the old one by a new relationship type (each old entity has one, or at most one
//!    where X may be empty);
//! 2. **a relationship type**, `K -> Y` with K a participant's key and Y attributes of the relationship
//!    type: Y moves to that participant;
//! 3. **a binary relationship type**, `K -> K'` between its participants' keys: the cardinality says
//!    it (each K has at most one K').
//!
//! Every other case gets an explanation and the relation split in two, without a change to the
//! diagram. The plan is made on a copy, so the dialog can show it before anything changes; applying it
//! is one undoable step (the editor's).

use std::collections::BTreeSet;

use crate::cardinality::{self, MIN_MAX, relationship_sides};
use crate::document::Document;
use crate::fd::{self, Ref, norm};
use crate::latex_text::plain_text;
use crate::model::{AttrItem, AttributeTree, Body, Coord, Edge, ElementKey, Node, Options};
use crate::normal::{self, Dep};
use crate::relational::{Marks, Overrides, Settings, to_text, transform};

/// Which cure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cure {
    /// an entity type of its own for the determinant and what it determines
    Split,
    /// the attributes move to the participant whose key determines them
    Move,
    /// the cardinality says it
    Cardinality,
    /// no change to the diagram: the explanation and the relation split in two
    None,
}

impl Cure {
    pub fn name(self) -> &'static str {
        match self {
            Cure::Split => "split",
            Cure::Move => "move",
            Cure::Cardinality => "cardinality",
            Cure::None => "none",
        }
    }
}

/// What *Normalise…* would do with a functional dependency.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub cure: Cure,
    /// the undo step's name: "Normalise: Zip, City to an entity type of their own"
    pub title: String,
    pub explanation: String,
    /// the diagram afterwards; `None` for [`Cure::None`] and when the names aren't valid
    pub result: Option<Document>,
    /// the relations before and afterwards, as in the plain-text schema
    pub before: Vec<String>,
    pub after: Vec<String>,
    /// the names asked for ([`Cure::Split`]): the new entity type's and the relationship type's
    pub entity: String,
    pub relationship: String,
    /// why the names can't be used
    pub error: Option<String>,
}

/// An FD of the diagram with what its names mean.
fn checked(doc: &Document, key: ElementKey) -> Option<fd::Checked> {
    match &doc.get(key)?.body {
        Body::Fd(f) => Some(fd::check(doc, key, f)),
        _ => None,
    }
}

fn label_of(doc: &Document, id: &str) -> String {
    crate::lineage::label_of(doc, id)
}

fn names(refs: &[Ref]) -> String {
    let mut seen: Vec<String> = Vec::new();
    for r in refs {
        let n = plain_text(&r.name);
        if !seen.contains(&n) {
            seen.push(n);
        }
    }
    seen.join(", ")
}

fn same(a: &Ref, b: &Ref) -> bool {
    a.owner == b.owner && norm(&a.name) == norm(&b.name) && a.side == b.side
}

fn set_of(refs: &[Ref]) -> BTreeSet<(String, String, Option<usize>)> {
    refs.iter().map(|r| (r.owner.clone(), norm(&r.name), r.side)).collect()
}

/// The relations of the plain-text schema, one line each.
fn relation_lines(doc: &Document) -> Vec<String> {
    let schema = transform(doc, &Settings::default(), &Overrides::new());
    to_text(&schema, Marks::Underscore, false, "")
        .lines()
        .map(str::trim)
        .filter(|l| l.contains(" : {("))
        .map(str::to_string)
        .collect()
}

/// The participant of relationship type `rid` whose key `r` is part of: the index of its side.
fn participant(doc: &Document, rid: &str, r: &Ref) -> Option<usize> {
    let sides = relationship_sides(doc, rid);
    sides.iter().enumerate().find_map(|(i, s)| {
        let side_ok = r.side.is_none_or(|x| x == i);
        let in_key = fd::identifying_key(doc, &s.entity)
            .iter()
            .any(|k| k.owner == r.owner && norm(&k.name) == norm(&r.name));
        (side_ok && in_key).then_some(i)
    })
}

/// Whether `refs` are exactly the key of side `i` of relationship type `rid`.
fn whole_key(doc: &Document, rid: &str, i: usize, refs: &[Ref]) -> bool {
    let sides = relationship_sides(doc, rid);
    let Some(s) = sides.get(i) else { return false };
    let key: BTreeSet<(String, String)> =
        fd::identifying_key(doc, &s.entity).iter().map(|k| (k.owner.clone(), norm(&k.name))).collect();
    let got: BTreeSet<(String, String)> = refs.iter().map(|r| (r.owner.clone(), norm(&r.name))).collect();
    !key.is_empty() && key == got
}

/// The top-level attribute of `owner` called `name`: in an attribute list (element, index) or a Chen
/// attribute (element, None).
fn find_attr(doc: &Document, owner: &str, name: &str) -> Option<(ElementKey, Option<usize>)> {
    for el in &doc.elements {
        match &el.body {
            Body::Attributes(t) if crate::model::endpoint_id(&t.node) == owner => {
                if let Some(i) = t.items.iter().position(|it| norm(&it.text) == norm(name)) {
                    return Some((el.key, Some(i)));
                }
            }
            Body::Node(n)
                if n.command == "attribute"
                    && n.opts.get("of").map(crate::model::endpoint_id) == Some(owner)
                    && norm(n.label.as_deref().unwrap_or("")) == norm(name) =>
            {
                return Some((el.key, None));
            }
            _ => {}
        }
    }
    None
}

fn pos_of(doc: &Document, id: &str) -> Option<(f64, f64)> {
    match doc.by_id(id)?.as_node()?.pos {
        Some(Coord::Numeric { x, y }) => Some((x, y)),
        _ => None,
    }
}

/// Moves top-level attributes of `from` to `to`: list items into `to`'s first list (a new one at
/// `after` where it has none), Chen attributes by their `of=`, shifted by `shift`. `keys`: the names
/// that become keys there (the others stop being keys).
fn move_attrs(
    doc: &mut Document,
    from: &str,
    to: &str,
    moved: &[String],
    keys: &[String],
    shift: (f64, f64),
    after: Option<ElementKey>,
) {
    let mut items: Vec<AttrItem> = Vec::new();
    for name in moved {
        let Some((key, idx)) = find_attr(doc, from, name) else { continue };
        let is_key = keys.iter().any(|k| norm(k) == norm(name));
        match idx {
            Some(i) => {
                let mut empty = false;
                if let Some(el) = doc.get_mut(key)
                    && let Body::Attributes(t) = &mut el.body
                    && i < t.items.len()
                {
                    let mut it = t.items.remove(i);
                    it.key = is_key;
                    if is_key {
                        it.unique = false;
                        it.group = None;
                    }
                    it.pos = None;
                    items.push(it);
                    empty = t.items.is_empty();
                    el.touch();
                }
                if empty {
                    doc.remove(key);
                }
            }
            None => {
                if let Some(el) = doc.get_mut(key)
                    && let Body::Node(n) = &mut el.body
                {
                    n.opts.set("of", Some(to));
                    if is_key {
                        n.opts.set("key", None);
                    } else {
                        n.opts.remove("key");
                    }
                    if let Some(Coord::Numeric { x, y }) = n.pos {
                        n.pos = Some(Coord::Numeric { x: x + shift.0, y: y + shift.1 });
                    }
                    el.touch();
                }
            }
        }
    }
    if items.is_empty() {
        return;
    }
    let list = doc.elements.iter().find_map(|el| match &el.body {
        Body::Attributes(t) if crate::model::endpoint_id(&t.node) == to => Some(el.key),
        _ => None,
    });
    match list {
        Some(key) => {
            if let Some(el) = doc.get_mut(key)
                && let Body::Attributes(t) = &mut el.body
            {
                // keys first, as they are usually written
                let (k, rest): (Vec<AttrItem>, Vec<AttrItem>) = items.into_iter().partition(|i| i.key);
                let at = t.items.iter().take_while(|i| i.key).count();
                t.items.splice(at..at, k);
                t.items.extend(rest);
                el.touch();
            }
        }
        None => {
            items.sort_by_key(|i| !i.key);
            let tree = AttributeTree { node: to.to_string(), items, opts: Options::new() };
            doc.add(Body::Attributes(tree), after);
        }
    }
}

/// The FDs of element `node` (their keys).
fn fds_of(doc: &Document, node: &str) -> Vec<ElementKey> {
    doc.elements
        .iter()
        .filter(|el| matches!(&el.body, Body::Fd(f) if f.node == node))
        .map(|el| el.key)
        .collect()
}

/// What happens to an FD when attributes move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FdFate {
    /// a key says it now
    Remove,
    /// all its names moved: it goes along
    Move,
}

/// What happens to the FDs of `node` (read in `doc`, before anything moves) when the attributes
/// `moved` go elsewhere: those whose left side is `det` and that stay within `det` and `moved` go (a key
/// says them then), the others within `moved` move along (their names stay).
fn fates(doc: &Document, node: &str, det: &[Ref], moved: &[Ref]) -> Vec<(ElementKey, FdFate)> {
    let det = set_of(det);
    let within: BTreeSet<_> = set_of(moved);
    let both: BTreeSet<_> = det.union(&within).cloned().collect();
    let mut out = Vec::new();
    for key in fds_of(doc, node) {
        let Some(c) = checked(doc, key) else { continue };
        if !c.valid() {
            continue;
        }
        let all: BTreeSet<_> = set_of(&c.lhs).union(&set_of(&c.rhs)).cloned().collect();
        if set_of(&c.lhs) == det && all.is_subset(&both) {
            out.push((key, FdFate::Remove));
        } else if all.is_subset(&within) {
            out.push((key, FdFate::Move));
        }
    }
    out
}

fn carry_fds(doc: &mut Document, to: &str, fates: &[(ElementKey, FdFate)]) {
    for (key, fate) in fates {
        match fate {
            FdFate::Remove => doc.remove(*key),
            FdFate::Move => {
                if let Some(el) = doc.get_mut(*key)
                    && let Body::Fd(f) = &mut el.body
                {
                    f.node = to.to_string();
                    el.touch();
                }
            }
        }
    }
}

/// The relation the FD is on, with its dependency in columns (for the explanation and the split).
fn on_relation(doc: &Document, key: ElementKey) -> Option<(normal::RelationFds, normal::Written)> {
    let report = normal::report_of(doc);
    report.relations.into_iter().find_map(|r| {
        let w = r.written.iter().find(|w| w.fd == key).cloned()?;
        Some((r, w))
    })
}

/// The relation split in two by `X -> Y`: (X ∪ Y) with key X, and the rest with X.
fn split_lines(rel: &normal::RelationFds, dep: &Dep) -> Vec<String> {
    let order = &rel.columns;
    let x = &dep.lhs;
    let c: normal::Cols = normal::closure(x, &rel.deps()).into_iter().filter(|c| order.contains(c)).collect();
    let r2: Vec<&String> = order.iter().filter(|o| !c.contains(*o) || x.contains(*o)).collect();
    let r1: Vec<&String> = order.iter().filter(|o| c.contains(*o)).collect();
    let r2set: normal::Cols = r2.iter().map(|s| (*s).clone()).collect();
    let k2 = normal::keys_within(&r2set, &rel.deps()).into_iter().next().unwrap_or_default();
    let line = |name: &str, cols: &[&String], key: &normal::Cols| {
        let shown: Vec<String> =
            cols.iter().map(|c| if key.contains(*c) { format!("_{c}_") } else { (*c).clone() }).collect();
        format!("{name} : {{({})}}", shown.join(", "))
    };
    let xs: Vec<&str> = order.iter().filter(|o| x.contains(*o)).map(|s| s.as_str()).collect();
    vec![line(&rel.relation, &r2, &k2), line(&format!("{}_{}", rel.relation, xs.join("_")), &r1, x)]
}

/// Adds the new elements to a copy of the diagram: the relationship type at the first spot, the entity
/// type at the second.
type Build<'a> = &'a dyn Fn(&mut Document, (f64, f64), (f64, f64));

/// A free spot for two new nodes in a row from `(x, y)`: the first direction that adds nothing
/// overlapping (else the one that adds least).
fn free_spot(doc: &Document, from: (f64, f64), build: Build) -> Document {
    let base = crate::arrange::figures(doc, crate::style::LabelLanguage::English, None);
    let score = |f: &crate::arrange::Figures| f.overlaps + f.through + f.close;
    let start = score(&base);
    let dirs = [
        (1.0, 0.0),
        (0.0, -1.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let mut best: Option<(usize, Document)> = None;
    for step in [1.0, 1.5] {
        for (dx, dy) in dirs {
            let (sx, sy) = (4.0 * step, 3.0 * step);
            let r = (from.0 + dx * sx, from.1 + dy * sy);
            let n = (from.0 + 2.0 * dx * sx, from.1 + 2.0 * dy * sy);
            let mut d = doc.clone();
            build(&mut d, r, n);
            let s = score(&crate::arrange::figures(&d, crate::style::LabelLanguage::English, None));
            if s <= start {
                return d;
            }
            if best.as_ref().is_none_or(|(b, _)| s < *b) {
                best = Some((s, d));
            }
        }
    }
    best.map_or_else(|| doc.clone(), |(_, d)| d)
}

fn node(command: &str, id: &str, label: &str, at: (f64, f64)) -> Body {
    Body::Node(Node {
        command: command.into(),
        id: id.into(),
        pos: Some(Coord::Numeric { x: round(at.0), y: round(at.1) }),
        label: Some(label.into()),
        opts: Options::new(),
        generalisation: None,
    })
}

fn round(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn link(src: &str, dst: &str, label: &str) -> Body {
    Body::Edge(Edge {
        command: "link".into(),
        src: src.into(),
        dst: dst.into(),
        label: Some(label.into()),
        opts: Options::new(),
    })
}

/// The default name of the new entity type: after its key (`Zip`).
fn default_entity(det: &[Ref]) -> String {
    let n = names(det).replace(", ", " ");
    let mut c = n.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => "New".into(),
    }
}

/// Why a label can't be the new entity type's or relationship type's.
fn name_error(doc: &Document, entity: &str, relationship: &str) -> Option<String> {
    if plain_text(entity).trim().is_empty() {
        return Some("The new entity type needs a name.".into());
    }
    if plain_text(relationship).trim().is_empty() {
        return Some("The new relationship type needs a name.".into());
    }
    let taken = doc.nodes().find(|n| {
        matches!(n.command.as_str(), "entity" | "relationship")
            && n.label.as_deref().is_some_and(|l| norm(l) == norm(entity))
    });
    taken.map(|n| format!("“{}” is the name of {} already.", plain_text(entity), n.id))
}

/// What *Normalise…* does with FD `key`, with the names given for a new entity type and relationship
/// type (`None`: the defaults).
pub fn plan(doc: &Document, key: ElementKey, entity: Option<&str>, relationship: Option<&str>) -> Plan {
    let before = relation_lines(doc);
    let mut p = Plan {
        cure: Cure::None,
        title: "Normalise".into(),
        explanation: String::new(),
        result: None,
        before: before.clone(),
        after: Vec::new(),
        entity: String::new(),
        relationship: String::new(),
        error: None,
    };
    let Some(c) = checked(doc, key) else {
        p.explanation = "There is no such functional dependency.".into();
        return p;
    };
    if !c.valid() || c.trivial() {
        p.explanation =
            "The functional dependency names something that isn't there (see the Problems pane).".into();
        return p;
    }
    let node = c.fd.node.clone();
    let what = label_of(doc, &node);
    let Some((rel, written)) = on_relation(doc, key) else {
        p.explanation = format!(
            "The functional dependency of {what} isn't on one relation, so it isn't checked (NF-7): nothing to normalise."
        );
        return p;
    };
    // the keys say it already: nothing to cure
    if !written.unenforced {
        p.explanation = format!(
            "The keys of {} say it already ({} is a key): nothing to normalise.",
            rel.relation,
            names(&c.lhs)
        );
        return p;
    }
    let dep = written.dep.clone();
    let all: normal::Cols = rel.columns.iter().cloned().collect();
    let undeclared = normal::is_superkey(&dep.lhs, &all, &rel.deps());
    let holder = c.holder.unwrap_or("");
    let own = |r: &Ref| r.owner == node && r.side.is_none();
    if holder == "entity type" {
        let top = |r: &Ref| find_attr(doc, &node, &r.name).is_some();
        let keyish = |r: &Ref| {
            crate::lineage::all_attributes(doc, &node)
                .iter()
                .any(|a| a.owner == r.owner && norm(&a.name) == norm(&r.name) && (a.key || a.unique))
        };
        let refs: Vec<&Ref> = c.lhs.iter().chain(&c.rhs).collect();
        if undeclared {
            p.explanation = format!(
                "{} determines everything in {}: it is a key the diagram doesn't declare. Mark it unique \
                 (+name, or [unique=group] for several attributes) and the schema enforces it; no relation \
                 breaks a normal form.",
                names(&c.lhs),
                rel.relation
            );
            return p;
        }
        if refs.iter().all(|r| own(r) && top(r)) && !c.rhs.iter().any(&keyish) {
            return split(doc, &c, entity, relationship, p);
        }
        p.explanation = format!(
            "{} -> {} breaks the normal form of {}, but the cure isn't one the program applies: {}. \
             Split, the relation would be:",
            names(&c.lhs),
            names(&c.rhs),
            rel.relation,
            if c.rhs.iter().any(&keyish) {
                "it determines a part of a key (the cure would identify the entity type differently)"
            } else {
                "it names an inherited key, an owner's key or a part of a composite attribute"
            }
        );
        p.after = split_lines(&rel, &dep);
        return p;
    }
    // a relationship type
    let sides = relationship_sides(doc, &node);
    let lhs_side: Option<usize> = {
        let ps: BTreeSet<Option<usize>> = c.lhs.iter().map(|r| participant(doc, &node, r)).collect();
        match ps.into_iter().collect::<Vec<_>>().as_slice() {
            [Some(i)] if whole_key(doc, &node, *i, &c.lhs) => Some(*i),
            _ => None,
        }
    };
    if let Some(i) = lhs_side {
        let rhs_own = c.rhs.iter().all(|r| own(r) && find_attr(doc, &node, &r.name).is_some());
        let rhs_side: BTreeSet<Option<usize>> = c.rhs.iter().map(|r| participant(doc, &node, r)).collect();
        if rhs_own {
            return move_to(doc, key, &c, i, p);
        }
        if let [Some(j)] = rhs_side.into_iter().collect::<Vec<_>>().as_slice()
            && *j != i
            && whole_key(doc, &node, *j, &c.rhs)
            && sides.len() == 2
        {
            return cardinality(doc, key, &c, i, *j, p);
        }
    }
    p.explanation = format!(
        "{} -> {} breaks the normal form of {}, but the cure isn't one the program applies yet \
         (an FD among the relationship type's own attributes, a determinant mixing keys and attributes, or \
         an n-ary relationship type; an associative entity type is often the cure). Split, the relation \
         would be:",
        names(&c.lhs),
        names(&c.rhs),
        rel.relation
    );
    p.after = split_lines(&rel, &dep);
    p
}

/// Cure 1: the determinant and what it determines become an entity type of their own.
fn split(
    doc: &Document,
    c: &fd::Checked,
    entity: Option<&str>,
    relationship: Option<&str>,
    mut p: Plan,
) -> Plan {
    let e = c.fd.node.clone();
    let what = label_of(doc, &e);
    // everything X determines in the written FDs of the entity type
    let mut y: Vec<Ref> = c.rhs.clone();
    for k in fds_of(doc, &e) {
        if let Some(o) = checked(doc, k)
            && o.valid()
            && set_of(&o.lhs) == set_of(&c.lhs)
        {
            for r in o.rhs {
                if !y.iter().any(|q| same(q, &r)) && !c.lhs.iter().any(|q| same(q, &r)) {
                    y.push(r);
                }
            }
        }
    }
    p.cure = Cure::Split;
    p.entity = entity.map_or_else(|| default_entity(&c.lhs), str::to_string);
    p.relationship = relationship.map_or_else(|| "has".to_string(), str::to_string);
    p.title = format!(
        "Normalise: {} to an entity type of {}",
        names(&c.lhs.iter().chain(&y).cloned().collect::<Vec<_>>()),
        if c.lhs.len() + y.len() == 1 { "its own" } else { "their own" }
    );
    // the minimum on the new side: 1 if the determinant is NOT NULL
    let required = c.lhs.iter().all(|r| match find_attr(doc, &e, &r.name) {
        Some((k, at)) => match (doc.get(k).map(|x| &x.body), at) {
            (Some(Body::Attributes(t)), Some(i)) => t.items.get(i).is_some_and(|it| it.required),
            (Some(Body::Node(n)), None) => n.opts.contains("required"),
            _ => false,
        },
        None => false,
    });
    let notation = cardinality::diagram_notation(doc);
    let (e_label, n_label) = if notation == MIN_MAX {
        (if required { "(1,1)" } else { "(0,1)" }, "(1,*)")
    } else {
        ("n", if required { "1" } else { "c" })
    };
    p.explanation = format!(
        "{x} determines {ys} but isn't a key of {what}: {x} and {ys} become an entity type of their own, \
         “{ent}”, with the key {x}, and {what} gets a relationship type “{rel}” to it: each {what} has {how} \
         {ent} ({why}). The functional dependency becomes the new entity type's key; the others within \
         {x} and {ys} move along.",
        x = names(&c.lhs),
        ys = names(&y),
        ent = plain_text(&p.entity),
        rel = plain_text(&p.relationship),
        how = if required { "exactly one" } else { "at most one" },
        why = if required {
            format!("{} is NOT NULL", names(&c.lhs))
        } else {
            format!("{} may be empty", names(&c.lhs))
        },
    );
    if let Some(err) = name_error(doc, &p.entity, &p.relationship) {
        p.error = Some(err);
        return p;
    }
    let Some(from) = pos_of(doc, &e) else {
        p.error = Some(format!("{what} has no position of its own in numbers."));
        return p;
    };
    let n_id = doc.unique_id(&plain_text(&p.entity));
    let mut ids_doc = doc.clone();
    ids_doc.insert(0, node("entity", &n_id, "", (0.0, 0.0)));
    let r_id = ids_doc.unique_id(&plain_text(&p.relationship));
    let det: Vec<String> = c.lhs.iter().map(|r| r.name.clone()).collect();
    let moved: Vec<String> = det.iter().cloned().chain(y.iter().map(|r| r.name.clone())).collect();
    let moved_refs: Vec<Ref> = c.lhs.iter().chain(&y).cloned().collect();
    let (ent, rel) = (p.entity.clone(), p.relationship.clone());
    let fates = fates(doc, &e, &c.lhs, &moved_refs);
    let result = free_spot(doc, from, &|d, rpos, npos| {
        let last = d.elements.last().map(|el| el.key);
        let nk = d.add(node("entity", &n_id, &ent, npos), last);
        let rk = d.add(node("relationship", &r_id, &rel, rpos), Some(nk));
        let l1 = d.add(link(&e, &r_id, e_label), Some(rk));
        let l2 = d.add(link(&r_id, &n_id, n_label), Some(l1));
        move_attrs(d, &e, &n_id, &moved, &det, (npos.0 - from.0, npos.1 - from.1), Some(l2));
        carry_fds(d, &n_id, &fates);
    });
    p.after = relation_lines(&result);
    p.result = Some(result);
    p
}

/// Cure 2: the relationship type's attributes move to the participant whose key determines them.
fn move_to(doc: &Document, key: ElementKey, c: &fd::Checked, side: usize, mut p: Plan) -> Plan {
    let r = c.fd.node.clone();
    let sides = relationship_sides(doc, &r);
    let Some(target) = sides.get(side).map(|s| s.entity.clone()) else { return p };
    let mut y: Vec<Ref> = c.rhs.clone();
    for k in fds_of(doc, &r) {
        if let Some(o) = checked(doc, k)
            && o.valid()
            && set_of(&o.lhs) == set_of(&c.lhs)
        {
            for x in o.rhs.into_iter().filter(|x| x.owner == r) {
                if !y.iter().any(|q| same(q, &x)) {
                    y.push(x);
                }
            }
        }
    }
    let (rel_name, ent_name) = (label_of(doc, &r), label_of(doc, &target));
    p.cure = Cure::Move;
    p.title = format!("Normalise: {} to {ent_name}", names(&y));
    p.explanation = format!(
        "{ys} depend{s} on {ent_name}'s key {k} alone, not on the whole of “{rel_name}”: {ys} move{s} from \
         “{rel_name}” to {ent_name}, where {k} identifies {them}.",
        ys = names(&y),
        k = names(&c.lhs),
        s = if y.len() == 1 { "s" } else { "" },
        them = if y.len() == 1 { "it" } else { "them" },
    );
    let shift = match (pos_of(doc, &r), pos_of(doc, &target)) {
        (Some(a), Some(b)) => (b.0 - a.0, b.1 - a.1),
        _ => (0.0, 0.0),
    };
    let mut d = doc.clone();
    let moved: Vec<String> = y.iter().map(|x| x.name.clone()).collect();
    let after = d.by_id(&target).map(|el| el.key);
    move_attrs(&mut d, &r, &target, &moved, &[], shift, after);
    // the FD goes (the participant's key says it); those among the moved attributes move along
    let mut fates = fates(doc, &r, &c.lhs, &y);
    if !fates.iter().any(|(k, _)| *k == key) {
        fates.push((key, FdFate::Remove));
    }
    carry_fds(&mut d, &target, &fates);
    p.after = relation_lines(&d);
    p.result = Some(d);
    p
}

/// Cure 3: the cardinality says that each K has at most one K'.
fn cardinality(
    doc: &Document,
    key: ElementKey,
    c: &fd::Checked,
    from: usize,
    to: usize,
    mut p: Plan,
) -> Plan {
    let r = c.fd.node.clone();
    let sides = relationship_sides(doc, &r);
    let (Some(a), Some(b)) = (sides.get(from), sides.get(to)) else { return p };
    let notation = cardinality::relationship_notation(doc, &r);
    let (an, bn) = (label_of(doc, &a.entity), label_of(doc, &b.entity));
    let rel_name = label_of(doc, &r);
    p.cure = Cure::Cardinality;
    p.title = format!("Normalise: each {an} with at most one {bn} in “{rel_name}”");
    if notation == "mixed" {
        p.cure = Cure::None;
        p.explanation = format!("“{rel_name}” mixes both notations: set its cardinalities first.");
        return p;
    }
    // n-notation: the label on the side of K' says how many K' each K has; min-max: the label on the
    // side of K how often each K takes part
    let (edge, label) = if notation == MIN_MAX {
        let lo = if a.card.text.is_empty() { "0".to_string() } else { a.card.lo.to_string() };
        (
            a.edge,
            format!("({},1)", if a.card.unknown_min { cardinality::UNKNOWN_MIN.to_string() } else { lo }),
        )
    } else {
        let optional = b.card.text.is_empty() || b.card.optional();
        (b.edge, if optional { "c".to_string() } else { "1".to_string() })
    };
    p.explanation = format!(
        "{k} determines {k2}: each {an} takes part in “{rel_name}” with at most one {bn}. The cardinality \
         says so ({label} {at}), and “{rel_name}” is then stored with {an}; the functional dependency \
         follows from {an}'s key.",
        k = names(&c.lhs),
        k2 = names(&c.rhs),
        at = if notation == MIN_MAX { format!("at {an}") } else { format!("at {bn}") },
    );
    let mut d = doc.clone();
    if let Some(el) = d.get_mut(edge)
        && let Body::Edge(e) = &mut el.body
    {
        e.label = Some(label.clone());
        el.touch();
    }
    d.remove(key);
    p.after = relation_lines(&d);
    p.result = Some(d);
    p
}

/// Applies a plan's result: the diagram afterwards; false where it changes nothing.
pub fn apply(doc: &mut Document, key: ElementKey, entity: Option<&str>, relationship: Option<&str>) -> bool {
    match plan(doc, key, entity, relationship).result {
        Some(d) => {
            *doc = d;
            true
        }
        None => false,
    }
}

/// The FD whose hint offers *Normalise…* for a dependency that breaks the next normal form.
pub fn fd_of(written: &[normal::Written], dep: &Dep) -> Option<ElementKey> {
    written.iter().find(|w| w.dep.lhs == dep.lhs).or_else(|| written.first()).map(|w| w.fd)
}
