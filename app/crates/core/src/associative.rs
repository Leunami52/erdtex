//! Associative entity types: what blocks turning one back into a relationship type, and the
//! conversion between an associative entity type and the equivalent weak entity type, identified
//! by its participants through Id dependencies (it gives the same relations).
//!
//! Both conversions keep the element's id, label, position and attribute lists, so the lines of
//! the relationship types that take part in it stay as they are.

use crate::cardinality::{MIN_MAX, N_NOTATION, associative_uses, relationship_notation, relationship_sides};
use crate::document::Document;
use crate::latex_text::plain_text;
use crate::model::{Body, Coord, Edge, ElementKey, Node, Options};
use crate::rules::double_bordered;

fn node<'a>(doc: &'a Document, id: &str) -> Option<&'a Node> {
    doc.by_id(id).and_then(|e| e.as_node())
}

fn name(doc: &Document, id: &str) -> String {
    let t = node(doc, id).map(|n| plain_text(n.label.as_deref().unwrap_or(""))).unwrap_or_default();
    if t.is_empty() { id.to_string() } else { t }
}

fn index(doc: &Document, key: ElementKey) -> Option<usize> {
    doc.elements.iter().position(|e| e.key == key)
}

fn edge(doc: &Document, key: ElementKey) -> Option<&Edge> {
    match &doc.get(key)?.body {
        Body::Edge(e) => Some(e),
        _ => None,
    }
}

fn pos(doc: &Document, id: &str) -> Option<(f64, f64)> {
    match node(doc, id)?.pos.as_ref()? {
        Coord::Numeric { x, y } => Some((*x, *y)),
        Coord::Raw(_) => None,
    }
}

fn link(src: &str, dst: &str, label: &str, role: &str, double: bool) -> Body {
    let mut opts = Options::new();
    if double {
        opts.set("double", None);
    }
    if !role.is_empty() {
        opts.set("role", Some(role));
    }
    Body::Edge(Edge {
        command: "link".into(),
        src: src.into(),
        dst: dst.into(),
        label: (!label.is_empty()).then(|| label.to_string()),
        opts,
    })
}

/// Why associative entity type `id` can't become a relationship type again (or weak): relationship
/// types take part in it.  Nothing if it can.
pub fn leave_refusal(doc: &Document, id: &str) -> Option<String> {
    let uses = associative_uses(doc, id);
    if uses.is_empty() {
        return None;
    }
    let names: Vec<String> = uses.iter().map(|u| format!("'{}'", name(doc, u))).collect();
    Some(format!(
        "{} {} part in '{}', which a relationship type can't have. Remove those lines first, or convert it to a weak entity type.",
        names.join(" and "),
        if names.len() == 1 { "takes" } else { "take" },
        name(doc, id)
    ))
}

/// One participant, with the line that joins it directly.
struct Part {
    entity: String,
    edge: ElementKey,
    label: String,
    role: String,
}

fn participants(doc: &Document, aid: &str) -> Result<Vec<Part>, String> {
    let mut out = Vec::new();
    for s in relationship_sides(doc, aid) {
        let e = edge(doc, s.edge).ok_or("a line is missing")?;
        let direct =
            (e.src_id() == aid && e.dst_id() == s.entity) || (e.dst_id() == aid && e.src_id() == s.entity);
        if !direct {
            return Err(format!(
                "'{}' is joined through a junction point; draw that line directly first.",
                name(doc, &s.entity)
            ));
        }
        out.push(Part {
            entity: s.entity.clone(),
            edge: s.edge,
            label: e.label.clone().unwrap_or_default(),
            role: e.opts.get("role").unwrap_or("").to_string(),
        });
    }
    Ok(out)
}

/// Why associative entity type `aid` can't be converted to the weak form; nothing if it can.
pub fn weak_form_refusal(doc: &Document, aid: &str) -> Option<String> {
    match node(doc, aid) {
        Some(n) if n.is_associative() => {}
        _ => return Some("This is not an associative entity type.".into()),
    }
    match participants(doc, aid) {
        Err(why) => Some(why),
        Ok(p) if p.len() < 2 => Some("It needs at least two participating entity types.".into()),
        Ok(_) if relationship_notation(doc, aid) == "mixed" => {
            Some("Its cardinalities mix n-notation and (min,max); use one of them first.".into())
        }
        Ok(_) => None,
    }
}

/// Associative entity type `aid` becomes the equivalent weak entity type: the same id, label,
/// position and attribute lists; for each participant an Id dependency (`has`) with the
/// cardinalities that say the same, in the relationship's notation.
pub fn to_weak_form(doc: &mut Document, aid: &str) -> Result<(), String> {
    if let Some(why) = weak_form_refusal(doc, aid) {
        return Err(why);
    }
    let parts = participants(doc, aid)?;
    let minmax = relationship_notation(doc, aid) == MIN_MAX;
    let here = pos(doc, aid);
    let binary = parts.len() == 2;
    // the cardinalities: at the owner, and at the weak entity type
    let cards: Vec<(String, String)> = parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if minmax {
                // how often an owner takes part: as in the relationship; each one exactly once
                (p.label.clone(), "(1,1)".to_string())
            } else {
                // each one has exactly one owner; an owner has as many as the other side says
                let other = if binary {
                    parts.get(1 - i).map(|o| o.label.clone()).unwrap_or_default()
                } else {
                    "n".into()
                };
                ("1".to_string(), other)
            }
        })
        .collect();
    let a_key = doc.by_id(aid).map(|e| e.key).ok_or("not found")?;
    if let Some(el) = doc.get_mut(a_key) {
        if let Body::Node(n) = &mut el.body {
            n.command = "entity".into();
            for k in ["associative", "rm", "rm key"] {
                n.opts.remove(k);
            }
            n.opts.set("weak", None);
        }
        el.touch();
    }
    for (p, (owner_card, dep_card)) in parts.iter().zip(cards) {
        let at = index(doc, p.edge).ok_or("a line is missing")? + 1;
        let rid = doc.unique_id(&format!("{aid}-{}", p.entity));
        let mut opts = Options::new();
        opts.set("dependency", Some("Id"));
        let mid = match (here, pos(doc, &p.entity)) {
            (Some((ax, ay)), Some((ex, ey))) => Some(Coord::numeric((ax + ex) / 2.0, (ay + ey) / 2.0)),
            _ => None,
        };
        doc.insert(
            at,
            Body::Node(Node {
                command: "relationship".into(),
                id: rid.clone(),
                pos: mid,
                label: Some("has".into()),
                opts,
                generalisation: None,
            }),
        );
        doc.insert(at + 1, link(&p.entity, &rid, &owner_card, &p.role, false));
        doc.insert(at + 2, link(&rid, aid, &dep_card, "", true));
        doc.remove(p.edge);
    }
    Ok(())
}

/// The Id dependencies that identify weak entity type `wid`: (relationship, owner, owner's line,
/// weak entity's line).
type Dependency = (String, String, ElementKey, ElementKey);

fn identifying(doc: &Document, wid: &str) -> Result<Vec<Dependency>, String> {
    match node(doc, wid) {
        Some(n) if n.command == "entity" && n.generalisation.is_none() && n.opts.is_on("weak") => {}
        _ => return Err("This is not a weak entity type.".into()),
    }
    let mut out = Vec::new();
    for e in doc.edges() {
        let other = if e.src_id() == wid {
            e.dst_id()
        } else if e.dst_id() == wid {
            e.src_id()
        } else {
            continue;
        };
        let Some(r) = node(doc, other) else { continue };
        if r.generalisation.is_some() || r.command == "partof" {
            return Err(format!(
                "It takes part in '{}', which an associative entity type can't.",
                name(doc, other)
            ));
        }
        if r.command != "relationship" || !double_bordered(Some(r)) {
            continue; // a relationship type it takes part in: stays
        }
        if r.opts.get("dependency") != Some("Id") {
            return Err(format!("'{}' is not an identification dependency (Id).", name(doc, other)));
        }
        let sides = relationship_sides(doc, other);
        let lines: Vec<(ElementKey, &Edge)> = doc
            .elements
            .iter()
            .filter_map(|el| match &el.body {
                Body::Edge(l) if l.src_id() == other || l.dst_id() == other => Some((el.key, l)),
                _ => None,
            })
            .collect();
        let owner = sides.iter().find(|s| s.entity != wid).map(|s| s.entity.clone());
        let (Some(owner), 2, 2) = (owner, sides.len(), lines.len()) else {
            return Err(format!(
                "'{}' joins more than the weak entity type and its owner.",
                name(doc, other)
            ));
        };
        if doc.attribute_trees(Some(other)).next().is_some() {
            return Err(format!("'{}' has attributes of its own.", name(doc, other)));
        }
        let find =
            |id: &str| lines.iter().find(|(_, l)| l.src_id() == id || l.dst_id() == id).map(|(k, _)| *k);
        let (Some(owner_line), Some(weak_line)) = (find(&owner), find(wid)) else {
            return Err(format!("'{}' is joined through a junction point.", name(doc, other)));
        };
        out.push((other.to_string(), owner, owner_line, weak_line));
    }
    if out.len() < 2 {
        return Err("It needs Id dependencies to at least two owners.".into());
    }
    Ok(out)
}

/// Why weak entity type `wid` can't be converted to an associative entity type; nothing if it can.
pub fn associative_refusal(doc: &Document, wid: &str) -> Option<String> {
    identifying(doc, wid).err()
}

/// Weak entity type `wid`, identified by two or more owners through Id dependencies and nothing
/// else, becomes the equivalent associative entity type: the dependencies go, the owners become
/// its participants, with the cardinalities that say the same.
pub fn from_weak_form(doc: &mut Document, wid: &str) -> Result<(), String> {
    let deps = identifying(doc, wid)?;
    let label = |k: ElementKey| edge(doc, k).and_then(|e| e.label.clone()).unwrap_or_default();
    let notations: Vec<&str> = deps.iter().map(|d| relationship_notation(doc, &d.0)).collect();
    let minmax = notations.contains(&MIN_MAX) && !notations.contains(&N_NOTATION);
    let binary = deps.len() == 2;
    let cards: Vec<String> = (0..deps.len())
        .map(|i| {
            if minmax {
                deps.get(i).map(|d| label(d.2)).unwrap_or_default()
            } else if binary {
                // as many of this owner per other owner as the other dependency allows per owner
                deps.get(1 - i).map(|d| label(d.3)).unwrap_or_default()
            } else {
                "n".into()
            }
        })
        .collect();
    let roles: Vec<String> = deps
        .iter()
        .map(|d| edge(doc, d.2).and_then(|e| e.opts.get("role")).unwrap_or("").to_string())
        .collect();
    let w_key = doc.by_id(wid).map(|e| e.key).ok_or("not found")?;
    if let Some(el) = doc.get_mut(w_key) {
        if let Body::Node(n) = &mut el.body {
            n.command = "relationship".into();
            n.opts.remove("weak");
            n.opts.set("associative", None);
        }
        el.touch();
    }
    for ((rid, owner, owner_line, weak_line), (card, role)) in deps.iter().zip(cards.iter().zip(roles)) {
        let at = index(doc, *owner_line).max(index(doc, *weak_line)).ok_or("a line is missing")? + 1;
        doc.insert(at, link(owner, wid, card, &role, false));
        if let Some(k) = doc.by_id(rid).map(|e| e.key) {
            doc.remove(k);
        }
    }
    Ok(())
}
