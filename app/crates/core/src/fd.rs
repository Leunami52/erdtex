//! Functional dependencies: `\fd{employee}{Zip -> City}`, on an entity type or a relationship type (ER),
//! an abstract type or a subtype (GSM). Which names an FD may use, what each means, and what is wrong
//! with an FD (rules ER-45 to ER-48, GSM-13).
//!
//! The names (rule ER-46):
//! - an entity type: its own attributes, the key attributes it inherits, and for a weak entity type its
//!   owners' keys;
//! - a relationship type: its own attributes and its participants' keys, written `Employee.EmpNo` (or
//!   `role.EmpNo`) where a bare name would be ambiguous;
//! - an abstract type or subtype (GSM): its attributes, own and inherited, by the line's label or the
//!   type it leads to.
//!
//! A composite attribute stands for its parts. Names are matched with case and spaces ignored.

use std::collections::HashSet;

use crate::document::{Document, Kind};
use crate::latex_text::plain_text;
use crate::lineage::{Attr, all_attributes, label_of};
use crate::model::{Body, ElementKey, Fd};

/// An attribute an FD refers to: `name` (as written) of element `owner`; `side` tells apart the sides of
/// a relationship type that take part with the same entity type (its index in the sides).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ref {
    pub owner: String,
    pub name: String,
    pub side: Option<usize>,
}

/// What a name of an FD means.
#[derive(Clone, Debug, PartialEq)]
pub enum Meaning {
    /// these attributes (several for a composite attribute)
    Attrs(Vec<Ref>),
    /// a multi-valued or derived attribute: no column of the relation (rule ER-45)
    Excluded(&'static str),
    /// more than one participant's key has this name: the qualified names to write instead
    Ambiguous(Vec<String>),
    Unknown,
}

/// The names an element's FDs may use.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    /// (normalised name, the name to show, its meaning)
    entries: Vec<(String, String, Meaning)>,
}

/// Case and spaces ignored, LaTeX as plain text.
pub fn norm(name: &str) -> String {
    plain_text(name).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Scope {
    fn add(&mut self, shown: &str, meaning: Meaning) {
        let key = norm(shown);
        if key.is_empty() {
            return;
        }
        match self.entries.iter_mut().find(|e| e.0 == key) {
            // the same name for different attributes (two participants' keys): ambiguous
            Some(e) => {
                if e.2 != meaning
                    && let (Meaning::Attrs(_), Meaning::Attrs(_)) | (Meaning::Ambiguous(_), Meaning::Attrs(_)) =
                        (&e.2, &meaning)
                {
                    e.2 = Meaning::Ambiguous(Vec::new());
                }
            }
            None => self.entries.push((key, shown.to_string(), meaning)),
        }
    }

    /// What `name` means here.
    pub fn resolve(&self, name: &str) -> Meaning {
        let key = norm(name);
        self.entries.iter().find(|e| e.0 == key).map_or(Meaning::Unknown, |e| e.2.clone())
    }

    /// The names to offer, in order.
    pub fn names(&self) -> Vec<String> {
        self.entries.iter().filter(|e| matches!(e.2, Meaning::Attrs(_))).map(|e| e.1.clone()).collect()
    }
}

/// What may hold FDs: "entity type", "relationship type", "object type"; None for anything else.
pub fn holder(doc: &Document, id: &str) -> Option<&'static str> {
    let n = doc.by_id(id)?.as_node()?;
    if n.generalisation.is_some() {
        return None;
    }
    match (doc.kind, n.command.as_str()) {
        (Kind::Er, "entity") => Some("entity type"),
        (Kind::Er, "relationship") => Some("relationship type"),
        (Kind::Gsm, "abstract" | "subtype") => Some("object type"),
        _ => None,
    }
}

/// The attributes with what each stands for: a composite attribute its parts (the leaves below it).
fn with_parts(attrs: &[Attr]) -> Vec<(&Attr, Vec<&Attr>)> {
    let mut out = Vec::new();
    for (i, a) in attrs.iter().enumerate() {
        let below: Vec<&Attr> = attrs.iter().skip(i + 1).take_while(|b| b.depth > a.depth).collect();
        let leaves: Vec<&Attr> = below
            .iter()
            .enumerate()
            .filter(|(j, b)| below.get(j + 1).is_none_or(|c| c.depth <= b.depth))
            .map(|(_, b)| *b)
            .collect();
        out.push((a, if leaves.is_empty() { vec![a] } else { leaves }));
    }
    out
}

/// An attribute's name: in GSM an unlabelled attribute line goes by the type it leads to.
fn attr_name(a: &Attr) -> &str {
    if a.name.trim().is_empty() { &a.r#type } else { &a.name }
}

fn refs(parts: &[&Attr], side: Option<usize>) -> Vec<Ref> {
    parts.iter().map(|p| Ref { owner: p.owner.clone(), name: attr_name(p).to_string(), side }).collect()
}

/// An inherited key a subtype's relation holds: one of a root supertype (the relations of subtypes
/// are keyed by the root's key; keys of supertypes in between are plain columns of theirs).
fn root_key(doc: &Document, a: &Attr) -> bool {
    a.key && crate::lineage::supertypes(doc, &a.owner).is_empty()
}

fn excluded(a: &Attr) -> Option<&'static str> {
    if a.multivalued {
        Some("multi-valued")
    } else if a.derived {
        Some("derived")
    } else {
        None
    }
}

/// The key attributes that identify an entity type in the relations of others: its own and inherited
/// keys; for a weak entity type also its owners'; for an associative entity type its participants'.
pub fn identifying_key(doc: &Document, id: &str) -> Vec<Attr> {
    fn walk(doc: &Document, id: &str, seen: &mut HashSet<String>, out: &mut Vec<Attr>) {
        if !seen.insert(id.to_string()) {
            return;
        }
        let attrs = all_attributes(doc, id);
        // a subtype is identified by its root's key
        let subtype = attrs.iter().any(Attr::inherited);
        for (a, parts) in with_parts(&attrs) {
            if a.key && a.depth == 0 && (!subtype || (a.inherited() && root_key(doc, a))) {
                out.extend(parts.into_iter().cloned());
            }
        }
        let Some(n) = doc.by_id(id).and_then(|e| e.as_node()) else { return };
        if n.is_associative() {
            for s in crate::cardinality::relationship_sides(doc, id) {
                walk(doc, &s.entity, seen, out);
            }
        } else if n.command == "entity" && n.opts.is_on("weak") && !crate::lineage::existence_only(doc, id) {
            for o in owners(doc, id) {
                walk(doc, &o, seen, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(doc, id, &mut HashSet::new(), &mut out);
    out
}

/// The entity types a weak entity type depends on: the other sides of the relationship types it is
/// linked to by a double line.
fn owners(doc: &Document, id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for e in doc.edges().filter(|e| e.opts.is_on("double")) {
        let other = if e.src_id() == id {
            e.dst_id()
        } else if e.dst_id() == id {
            e.src_id()
        } else {
            continue;
        };
        if doc.by_id(other).and_then(|x| x.as_node()).is_some_and(|n| n.command == "relationship") {
            for s in crate::cardinality::relationship_sides(doc, other) {
                if s.entity != id && !out.contains(&s.entity) {
                    out.push(s.entity);
                }
            }
        }
    }
    out
}

/// The names the FDs of element `id` may use; None if it can't hold FDs.
pub fn scope(doc: &Document, id: &str) -> Option<Scope> {
    let kind = holder(doc, id)?;
    let mut sc = Scope::default();
    match kind {
        "entity type" => {
            let attrs = all_attributes(doc, id);
            for (a, parts) in with_parts(&attrs) {
                // inherited: only the root's key, which the subtype's relation holds
                if a.inherited() && !root_key(doc, a) {
                    continue;
                }
                sc.add(
                    &a.name,
                    excluded(a).map_or_else(|| Meaning::Attrs(refs(&parts, None)), Meaning::Excluded),
                );
            }
            let owned = !crate::lineage::existence_only(doc, id);
            for o in owners(doc, id).into_iter().filter(|_| owned) {
                for k in identifying_key(doc, &o) {
                    sc.add(&k.name, Meaning::Attrs(refs(&[&k], None)));
                    sc.add(&format!("{}.{}", label_of(doc, &o), k.name), Meaning::Attrs(refs(&[&k], None)));
                }
            }
        }
        "relationship type" => {
            let attrs = all_attributes(doc, id);
            for (a, parts) in with_parts(&attrs) {
                sc.add(
                    &a.name,
                    excluded(a).map_or_else(|| Meaning::Attrs(refs(&parts, None)), Meaning::Excluded),
                );
            }
            let sides = crate::cardinality::relationship_sides(doc, id);
            let same = |e: &str| sides.iter().filter(|s| s.entity == e).count() > 1;
            for (i, s) in sides.iter().enumerate() {
                let side = same(&s.entity).then_some(i);
                for k in identifying_key(doc, &s.entity) {
                    let r = Meaning::Attrs(refs(&[&k], side));
                    if !s.role.is_empty() {
                        let q = format!("{}.{}", plain_text(&s.role), k.name);
                        sc.add(&q, r.clone());
                    }
                    if side.is_none() {
                        let q = format!("{}.{}", label_of(doc, &s.entity), k.name);
                        sc.add(&q, r.clone());
                    }
                    sc.add(&k.name, r);
                }
            }
            // the qualified names to suggest for an ambiguous one
            let all: Vec<(String, String)> = sc.entries.iter().map(|e| (e.0.clone(), e.1.clone())).collect();
            for e in &mut sc.entries {
                if let Meaning::Ambiguous(v) = &mut e.2 {
                    *v = all
                        .iter()
                        .filter(|(k, _)| k.ends_with(&format!(".{}", e.0)))
                        .map(|(_, shown)| shown.clone())
                        .collect();
                }
            }
        }
        _ => {
            for a in all_attributes(doc, id) {
                let m = Meaning::Attrs(refs(&[&a], None));
                if a.multivalued {
                    sc.add(&a.name, Meaning::Excluded("multi-valued"));
                    sc.add(&a.r#type, Meaning::Excluded("multi-valued"));
                } else {
                    sc.add(&a.name, m.clone());
                    sc.add(&a.r#type, m);
                }
            }
        }
    }
    Some(sc)
}

/// An FD as checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub key: ElementKey,
    pub fd: Fd,
    /// what holds it ("entity type", …); None: it can't hold FDs, or doesn't exist
    pub holder: Option<&'static str>,
    pub unknown: Vec<String>,
    /// (name, qualified names to write instead)
    pub ambiguous: Vec<(String, Vec<String>)>,
    /// (name, "multi-valued" / "derived")
    pub excluded: Vec<(String, &'static str)>,
    pub lhs: Vec<Ref>,
    pub rhs: Vec<Ref>,
}

impl Checked {
    /// No arrow, or a side without names.
    pub fn malformed(&self) -> Option<&'static str> {
        if !self.fd.arrow {
            Some("it has no ->")
        } else if self.fd.lhs.is_empty() || self.fd.rhs.is_empty() {
            Some("it needs names on both sides of ->")
        } else {
            None
        }
    }

    /// Every name means attributes it may use.
    pub fn valid(&self) -> bool {
        self.holder.is_some()
            && self.malformed().is_none()
            && self.unknown.is_empty()
            && self.ambiguous.is_empty()
            && self.excluded.is_empty()
    }

    /// Valid, and all it determines is part of its determinant.
    pub fn trivial(&self) -> bool {
        self.valid() && self.rhs.iter().all(|r| self.lhs.contains(r))
    }
}

/// Checks one FD.
pub fn check(doc: &Document, key: ElementKey, fd: &Fd) -> Checked {
    let mut c = Checked {
        key,
        fd: fd.clone(),
        holder: holder(doc, &fd.node),
        unknown: vec![],
        ambiguous: vec![],
        excluded: vec![],
        lhs: vec![],
        rhs: vec![],
    };
    let Some(sc) = scope(doc, &fd.node) else { return c };
    for (names, out) in [(&fd.lhs, 0), (&fd.rhs, 1)] {
        for n in names {
            match sc.resolve(n) {
                Meaning::Attrs(r) => {
                    let side = if out == 0 { &mut c.lhs } else { &mut c.rhs };
                    for x in r {
                        if !side.contains(&x) {
                            side.push(x);
                        }
                    }
                }
                Meaning::Excluded(why) => c.excluded.push((n.clone(), why)),
                Meaning::Ambiguous(q) => c.ambiguous.push((n.clone(), q)),
                Meaning::Unknown => c.unknown.push(n.clone()),
            }
        }
    }
    c
}

/// Every FD of the document, checked, in the file's order.
pub fn check_all(doc: &Document) -> Vec<Checked> {
    doc.elements
        .iter()
        .filter_map(|e| match &e.body {
            Body::Fd(f) => Some(check(doc, e.key, f)),
            _ => None,
        })
        .collect()
}

/// The FDs of an element, in the file's order.
pub fn of_element<'a>(doc: &'a Document, id: &str) -> Vec<(ElementKey, &'a Fd)> {
    doc.elements
        .iter()
        .filter_map(|e| match &e.body {
            Body::Fd(f) if f.node == id => Some((e.key, f)),
            _ => None,
        })
        .collect()
}

/// Where a new FD of element `id` goes: after its last FD, else after its attribute list, else after it.
pub fn insert_index(doc: &Document, id: &str) -> usize {
    let mut at = None;
    for (i, e) in doc.elements.iter().enumerate() {
        let mine = match &e.body {
            Body::Fd(f) => f.node == id,
            Body::Attributes(t) => crate::model::endpoint_id(&t.node) == id,
            Body::Node(n) => n.id == id || n.opts.get("of").is_some_and(|o| crate::text::strip(o) == id),
            _ => false,
        };
        if mine {
            at = Some(i + 1);
        }
    }
    at.unwrap_or(doc.elements.len())
}

/// After attribute `old` of element `owner` was renamed to `new`: the FDs that meant it name it anew,
/// keeping a qualifier (`Employee.EmpNo`). `before` is the document before the renaming, where the FDs
/// are resolved. Returns whether an FD changed.
pub fn rename_attribute(before: &Document, doc: &mut Document, owner: &str, old: &str, new: &str) -> bool {
    let target = |r: &Ref| r.owner == owner && norm(&r.name) == norm(old);
    let mut changes: Vec<(ElementKey, Fd)> = Vec::new();
    for e in &before.elements {
        let Body::Fd(f) = &e.body else { continue };
        let Some(sc) = scope(before, &f.node) else { continue };
        let mut g = f.clone();
        let mut changed = false;
        for n in g.lhs.iter_mut().chain(g.rhs.iter_mut()) {
            if let Meaning::Attrs(r) = sc.resolve(n)
                && r.len() == 1
                && r.iter().all(target)
            {
                let renamed = match n.rsplit_once('.') {
                    Some((q, last)) if norm(last) == norm(old) => format!("{q}.{new}"),
                    _ => new.to_string(),
                };
                if *n != renamed {
                    *n = renamed;
                    changed = true;
                }
            }
        }
        if changed {
            changes.push((e.key, g));
        }
    }
    let any = !changes.is_empty();
    for (k, g) in changes {
        if let Some(el) = doc.get_mut(k) {
            el.body = Body::Fd(g);
            el.touch();
        }
    }
    any
}

/// After element `key` was edited (an attribute list, a Chen attribute, an attribute line): the
/// attributes it defines whose names changed are renamed in the FDs. Attributes are matched by their
/// place; if the element defines more or fewer of them now, nothing is renamed. Returns whether an FD
/// changed.
pub fn follow_renames(before: &Document, doc: &mut Document, key: ElementKey) -> bool {
    let holders: Vec<String> =
        before.nodes().filter(|n| holder(before, &n.id).is_some()).map(|n| n.id.clone()).collect();
    let mut renames: Vec<(String, String, String)> = Vec::new();
    for h in &holders {
        let defined = |d: &Document| -> Vec<String> {
            all_attributes(d, h)
                .into_iter()
                .filter(|a| !a.inherited() && a.source.element == key)
                .map(|a| attr_name(&a).to_string())
                .collect()
        };
        let (old, new) = (defined(before), defined(doc));
        if old.len() != new.len() {
            continue;
        }
        for (o, n) in old.into_iter().zip(new) {
            if norm(&o) != norm(&n) && !o.trim().is_empty() && !n.trim().is_empty() {
                renames.push((h.clone(), o, n));
            }
        }
    }
    let mut any = false;
    for (owner, old, new) in renames {
        any |= rename_attribute(before, doc, &owner, &old, &new);
    }
    any
}

/// The FDs that follow from an entity type's key and unique attributes (each determines the rest), as
/// text; a relationship type's from the keys of its own relation, in column names (none if it is folded
/// into an entity type's relation).
pub fn implied(doc: &Document, id: &str) -> Vec<String> {
    match holder(doc, id) {
        Some("entity type") => {}
        Some(_) => return crate::normal::implied_of_relationship(doc, id),
        None => return Vec::new(),
    }
    let attrs = all_attributes(doc, id);
    let top: Vec<&Attr> = attrs
        .iter()
        .filter(|a| a.depth == 0 && excluded(a).is_none() && (!a.inherited() || root_key(doc, a)))
        .collect();
    let keys: Vec<&str> = top.iter().filter(|a| a.key).map(|a| attr_name(a)).collect();
    let mut out = Vec::new();
    let mut add = |det: Vec<&str>| {
        let rest: Vec<&str> = top.iter().map(|a| attr_name(a)).filter(|n| !det.contains(n)).collect();
        if !det.is_empty() && !rest.is_empty() {
            out.push(format!("{} -> {}", det.join(", "), rest.join(", ")));
        }
    };
    add(keys);
    for a in top.iter().filter(|a| a.unique) {
        add(vec![attr_name(a)]);
    }
    out
}

/// Removes one name from an FD (a fix).
pub fn remove_name(doc: &mut Document, key: ElementKey, name: &str) {
    if let Some(el) = doc.get_mut(key)
        && let Body::Fd(f) = &mut el.body
    {
        f.lhs.retain(|n| norm(n) != norm(name));
        f.rhs.retain(|n| norm(n) != norm(name));
        el.touch();
    }
}
