//! Normal forms (ROADMAP_FD.md, Milestone 2): the functional dependencies written in the diagram
//! (`fd.rs`), translated to the columns of the relations the transformation builds, with those that
//! follow from each relation's keys; for each relation its candidate keys, a minimal cover, its normal
//! form (1NF to BCNF) and the dependencies that break the next one.
//!
//! The algorithms are the textbook ones, on sets of column names: the closure of a set under a set of
//! dependencies; candidate keys (every key holds the columns no dependency determines; the others are
//! tried by size, supersets of keys skipped); a minimal cover (single columns on the right, no
//! extraneous column on the left, no redundant dependency).

use std::collections::{BTreeSet, HashMap};

use crate::document::Document;
use crate::fd::{Ref, norm};
use crate::model::ElementKey;
use crate::relational::{Overrides, Relation, Schema, Settings, transform};

pub type Cols = BTreeSet<String>;

/// A functional dependency between columns of one relation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dep {
    pub lhs: Cols,
    pub rhs: Cols,
}

impl Dep {
    pub fn new<I: IntoIterator<Item = S>, J: IntoIterator<Item = S>, S: Into<String>>(lhs: I, rhs: J) -> Dep {
        Dep { lhs: lhs.into_iter().map(Into::into).collect(), rhs: rhs.into_iter().map(Into::into).collect() }
    }

    /// `A, B -> C`, the columns in the relation's order where `order` is given.
    pub fn text(&self, order: &[String]) -> String {
        let sorted = |s: &Cols| -> Vec<String> {
            let mut v: Vec<String> = s.iter().cloned().collect();
            v.sort_by_key(|c| order.iter().position(|o| o == c).unwrap_or(usize::MAX));
            v
        };
        format!("{} -> {}", sorted(&self.lhs).join(", "), sorted(&self.rhs).join(", "))
    }
}

/// The columns `x` determines.
pub fn closure(x: &Cols, deps: &[Dep]) -> Cols {
    let mut out = x.clone();
    loop {
        let before = out.len();
        for d in deps {
            if d.lhs.is_subset(&out) {
                out.extend(d.rhs.iter().cloned());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

pub fn is_superkey(x: &Cols, all: &Cols, deps: &[Dep]) -> bool {
    all.is_subset(&closure(x, deps))
}

/// How many subsets the search for candidate keys tries at most.
const KEY_SEARCH_LIMIT: usize = 1 << 16;

/// The candidate keys of a relation, smallest first; `false` if the search stopped at its limit.
pub fn candidate_keys(all: &Cols, deps: &[Dep]) -> (Vec<Cols>, bool) {
    let determined: Cols = deps.iter().flat_map(|d| d.rhs.difference(&d.lhs).cloned()).collect();
    let core: Cols = all.difference(&determined).cloned().collect();
    if is_superkey(&core, all, deps) {
        return (vec![core], true);
    }
    // the others that could be part of a key: those on some left side
    let middle: Vec<String> = all
        .iter()
        .filter(|c| !core.contains(*c) && deps.iter().any(|d| d.lhs.contains(*c)))
        .cloned()
        .collect();
    let mut keys: Vec<Cols> = Vec::new();
    let mut tried = 0usize;
    for size in 1..=middle.len() {
        let mut idx: Vec<usize> = (0..size).collect();
        loop {
            tried += 1;
            if tried > KEY_SEARCH_LIMIT {
                return (keys, false);
            }
            let mut k = core.clone();
            k.extend(idx.iter().filter_map(|i| middle.get(*i).cloned()));
            if !keys.iter().any(|f| f.is_subset(&k)) && is_superkey(&k, all, deps) {
                keys.push(k);
            }
            // the next combination of `size` out of `middle`
            let n = middle.len();
            let Some(pos) = (0..size).rev().find(|&p| idx.get(p).is_some_and(|&v| v < n - size + p)) else {
                break;
            };
            if let Some(v) = idx.get_mut(pos) {
                *v += 1;
            }
            let start = idx.get(pos).copied().unwrap_or(0);
            for (j, q) in (pos + 1..size).enumerate() {
                if let Some(v) = idx.get_mut(q) {
                    *v = start + j + 1;
                }
            }
        }
    }
    if keys.is_empty() {
        keys.push(all.clone());
    }
    (keys, true)
}

/// A minimal cover: single columns on the right, nothing extraneous on the left, nothing redundant;
/// dependencies with the same left side are put together at the end.
pub fn minimal_cover(deps: &[Dep]) -> Vec<Dep> {
    let mut f: Vec<Dep> = Vec::new();
    for d in deps {
        for a in d.rhs.difference(&d.lhs) {
            let s = Dep { lhs: d.lhs.clone(), rhs: [a.clone()].into() };
            if !f.contains(&s) {
                f.push(s);
            }
        }
    }
    // extraneous columns on the left
    for i in 0..f.len() {
        while let Some(d) = f.get(i).cloned()
            && d.lhs.len() >= 2
        {
            let smaller = d.lhs.iter().find_map(|b| {
                let mut l = d.lhs.clone();
                l.remove(b);
                d.rhs.is_subset(&closure(&l, &f)).then_some(l)
            });
            match (smaller, f.get_mut(i)) {
                (Some(l), Some(x)) => x.lhs = l,
                _ => break,
            }
        }
    }
    let mut seen = BTreeSet::new();
    f.retain(|d| seen.insert(d.clone()));
    // redundant dependencies
    let mut i = 0;
    while i < f.len() {
        let Some(d) = f.get(i).cloned() else { break };
        let rest: Vec<Dep> = f.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.clone()).collect();
        if d.rhs.is_subset(&closure(&d.lhs, &rest)) {
            f.remove(i);
        } else {
            i += 1;
        }
    }
    combine(&f)
}

/// Dependencies with the same left side as one.
pub fn combine(deps: &[Dep]) -> Vec<Dep> {
    let mut out: Vec<Dep> = Vec::new();
    for d in deps {
        match out.iter_mut().find(|o| o.lhs == d.lhs) {
            Some(o) => o.rhs.extend(d.rhs.iter().cloned()),
            None => out.push(d.clone()),
        }
    }
    out
}

/// The normal forms, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NormalForm {
    First,
    Second,
    Third,
    Bcnf,
}

impl NormalForm {
    pub fn name(self) -> &'static str {
        match self {
            NormalForm::First => "1NF",
            NormalForm::Second => "2NF",
            NormalForm::Third => "3NF",
            NormalForm::Bcnf => "BCNF",
        }
    }

    /// The rule of the rule books about breaking the next normal form.
    pub fn next_rule(self) -> &'static str {
        match self {
            NormalForm::First => "NF-4",
            NormalForm::Second => "NF-5",
            NormalForm::Third | NormalForm::Bcnf => "NF-6",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    pub keys: Vec<Cols>,
    /// false: the search for keys stopped at its limit (very many columns)
    pub keys_complete: bool,
    pub cover: Vec<Dep>,
    pub form: NormalForm,
    /// the dependencies that break the next normal form (none in BCNF)
    pub breaking: Vec<Dep>,
}

/// The normal form of a relation with columns `all` and dependencies `deps`.
pub fn analyse(all: &Cols, deps: &[Dep]) -> Analysis {
    let (keys, keys_complete) = candidate_keys(all, deps);
    let prime: Cols = keys.iter().flatten().cloned().collect();
    let cover = minimal_cover(deps);
    let singles: Vec<Dep> = cover
        .iter()
        .flat_map(|d| d.rhs.iter().map(move |a| Dep { lhs: d.lhs.clone(), rhs: [a.clone()].into() }))
        .collect();
    // 2NF: a non-prime column determined by a part of a key
    let mut partial: Vec<Dep> = Vec::new();
    for k in keys.iter().filter(|k| k.len() > 1 && k.len() <= 12) {
        let cols: Vec<&String> = k.iter().collect();
        let n = cols.len();
        let mut parts: Vec<Cols> = (1..(1usize << n) - 1)
            .map(|m| {
                cols.iter()
                    .enumerate()
                    .filter(|(i, _)| m & (1 << i) != 0)
                    .map(|(_, c)| (*c).clone())
                    .collect()
            })
            .collect();
        parts.sort_by_key(BTreeSet::len);
        for s in parts {
            let reported: Cols =
                partial.iter().filter(|p| p.lhs.is_subset(&s)).flat_map(|p| p.rhs.iter().cloned()).collect();
            let bad: Cols = closure(&s, deps)
                .into_iter()
                .filter(|a| !s.contains(a) && !prime.contains(a) && !reported.contains(a))
                .collect();
            if !bad.is_empty() && !partial.iter().any(|p| p.lhs == s) {
                partial.push(Dep { lhs: s, rhs: bad });
            }
        }
    }
    let not_key = |d: &&Dep| !is_superkey(&d.lhs, all, deps);
    let transitive: Vec<Dep> = singles
        .iter()
        .filter(not_key)
        .filter(|d| d.rhs.iter().all(|a| !prime.contains(a)))
        .cloned()
        .collect();
    let bcnf: Vec<Dep> = singles.iter().filter(not_key).cloned().collect();
    let (form, breaking) = if !partial.is_empty() {
        (NormalForm::First, partial)
    } else if !transitive.is_empty() {
        (NormalForm::Second, combine(&transitive))
    } else if !bcnf.is_empty() {
        (NormalForm::Third, combine(&bcnf))
    } else {
        (NormalForm::Bcnf, Vec::new())
    };
    Analysis { keys, keys_complete, cover, form, breaking }
}

// -- decompositions (F12) ---------------------------------------------------------------------------

/// One relation of a decomposition: its columns and its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub cols: Cols,
    pub key: Cols,
}

/// A relation decomposed: the pieces, the steps that led to them (as text), the dependencies no piece
/// keeps any more (BCNF may lose some) and whether every piece could be searched to the end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decomposition {
    pub pieces: Vec<Piece>,
    pub steps: Vec<String>,
    pub lost: Vec<Dep>,
    pub complete: bool,
}

/// How many columns a piece may have for the search of subsets (2^n of them).
const SUBSET_LIMIT: usize = 14;

fn sorted(c: &Cols, order: &[String]) -> String {
    let mut v: Vec<&String> = c.iter().collect();
    v.sort_by_key(|x| order.iter().position(|o| o == *x).unwrap_or(usize::MAX));
    v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
}

/// The subsets of `cols`, smallest first (the empty and the full set left out).
fn proper_subsets(cols: &Cols) -> Vec<Cols> {
    let v: Vec<&String> = cols.iter().collect();
    let n = v.len();
    let mut out: Vec<Cols> = (1..(1usize << n).saturating_sub(1))
        .map(|m| v.iter().enumerate().filter(|(i, _)| m & (1 << i) != 0).map(|(_, c)| (*c).clone()).collect())
        .collect();
    out.sort_by_key(BTreeSet::len);
    out
}

/// The keys of a piece of a relation under the relation's dependencies: its smallest subsets that
/// determine all its columns.
pub fn keys_within(piece: &Cols, deps: &[Dep]) -> Vec<Cols> {
    if piece.len() > SUBSET_LIMIT {
        return vec![piece.clone()];
    }
    let mut keys: Vec<Cols> = Vec::new();
    for s in proper_subsets(piece) {
        if !keys.iter().any(|k| k.is_subset(&s)) && piece.is_subset(&closure(&s, deps)) {
            keys.push(s);
        }
    }
    if keys.is_empty() {
        keys.push(piece.clone());
    }
    keys
}

/// A dependency `X -> Y` that breaks BCNF within `piece` (X determines more of the piece than itself,
/// but not all of it): X and what it determines in the piece.
fn bcnf_violation(piece: &Cols, deps: &[Dep]) -> Option<(Cols, Cols)> {
    proper_subsets(piece).into_iter().find_map(|x| {
        let c: Cols = closure(&x, deps).intersection(piece).cloned().collect();
        (c.len() > x.len() && c != *piece).then_some((x, c))
    })
}

/// Whether the pieces together keep dependency `d` (each piece applying what it holds).
pub fn preserved(d: &Dep, pieces: &[Piece], deps: &[Dep]) -> bool {
    let mut z = d.lhs.clone();
    loop {
        let before = z.len();
        for p in pieces {
            let inside: Cols = z.intersection(&p.cols).cloned().collect();
            let more: Cols = closure(&inside, deps).intersection(&p.cols).cloned().collect();
            z.extend(more);
        }
        if z.len() == before {
            return d.rhs.is_subset(&z);
        }
    }
}

/// The BCNF decomposition: split off `X ∪ Y` for a dependency `X -> Y` that breaks BCNF, keep
/// `X` with the rest, until no piece breaks it. Lossless; it may lose dependencies.
pub fn bcnf_decomposition(all: &Cols, deps: &[Dep], order: &[String]) -> Decomposition {
    let mut out = Decomposition { complete: true, ..Decomposition::default() };
    let mut queue = vec![all.clone()];
    let mut done: Vec<Cols> = Vec::new();
    while let Some(r) = queue.pop() {
        if r.len() > SUBSET_LIMIT {
            out.complete = false;
            done.push(r);
            continue;
        }
        match bcnf_violation(&r, deps) {
            Some((x, c)) => {
                let rest: Cols = r.difference(&c).chain(x.iter()).cloned().collect();
                let y: Cols = c.difference(&x).cloned().collect();
                out.steps.push(format!(
                    "{} -> {} breaks BCNF in ({}): ({}) and ({})",
                    sorted(&x, order),
                    sorted(&y, order),
                    sorted(&r, order),
                    sorted(&c, order),
                    sorted(&rest, order)
                ));
                // the rest first, so that the piece keeping the key stays in front
                queue.push(c);
                queue.push(rest);
            }
            None => done.push(r),
        }
    }
    out.pieces = done
        .into_iter()
        .map(|cols| {
            let key = keys_within(&cols, deps).into_iter().next().unwrap_or_else(|| cols.clone());
            Piece { cols, key }
        })
        .collect();
    out.lost = minimal_cover(deps)
        .into_iter()
        .flat_map(|d| {
            d.rhs.iter().map(move |a| Dep { lhs: d.lhs.clone(), rhs: [a.clone()].into() }).collect::<Vec<_>>()
        })
        .filter(|d| !preserved(d, &out.pieces, deps))
        .collect();
    out.lost = combine(&out.lost);
    out
}

/// The 3NF synthesis: a relation for each left side of a minimal cover with all it determines, one
/// for a candidate key where none holds one, and none within another. Lossless and keeps every
/// dependency.
pub fn synthesis_3nf(all: &Cols, deps: &[Dep], order: &[String]) -> Decomposition {
    let mut out = Decomposition { complete: true, ..Decomposition::default() };
    let mut pieces: Vec<Piece> = Vec::new();
    for d in minimal_cover(deps) {
        let cols: Cols = d.lhs.union(&d.rhs).cloned().collect();
        out.steps.push(format!("{} gives ({})", d.text(order), sorted(&cols, order)));
        pieces.push(Piece { cols, key: d.lhs });
    }
    let (keys, complete) = candidate_keys(all, deps);
    out.complete = complete;
    if !pieces.iter().any(|p| keys.iter().any(|k| k.is_subset(&p.cols))) {
        let k = keys.into_iter().next().unwrap_or_else(|| all.clone());
        out.steps.push(format!("no relation holds a key: ({}) added", sorted(&k, order)));
        pieces.push(Piece { cols: k.clone(), key: k });
    }
    let mut kept: Vec<Piece> = Vec::new();
    for (i, p) in pieces.iter().enumerate() {
        let within = pieces
            .iter()
            .enumerate()
            .any(|(j, q)| j != i && p.cols.is_subset(&q.cols) && (p.cols != q.cols || j < i));
        if within {
            out.steps.push(format!("({}) left out: within another", sorted(&p.cols, order)));
        } else {
            kept.push(p.clone());
        }
    }
    // the piece with a candidate key first: it keeps the relation's name
    let (keys, _) = candidate_keys(all, deps);
    kept.sort_by_key(|p| !keys.iter().any(|k| k.is_subset(&p.cols)));
    out.pieces = kept;
    out
}

// -- the diagram's dependencies on the schema's relations -----------------------------------------

/// A written dependency on a relation.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    /// the `\fd`
    pub fd: ElementKey,
    /// the element it belongs to
    pub node: String,
    pub dep: Dep,
    /// it doesn't follow from the relation's keys: the schema doesn't enforce it
    pub unenforced: bool,
}

/// A relation with written dependencies.
#[derive(Clone, Debug, PartialEq)]
pub struct RelationFds {
    pub relation: String,
    /// its columns, in order
    pub columns: Vec<String>,
    pub written: Vec<Written>,
    /// from its primary key and further candidate keys
    pub implied: Vec<Dep>,
    pub analysis: Analysis,
}

impl RelationFds {
    /// All its dependencies: written and from the keys.
    pub fn deps(&self) -> Vec<Dep> {
        self.written.iter().map(|w| w.dep.clone()).chain(self.implied.iter().cloned()).collect()
    }
}

/// A written dependency that couldn't be put on one relation.
#[derive(Clone, Debug, PartialEq)]
pub struct Unchecked {
    pub fd: ElementKey,
    pub node: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Report {
    /// the relations that have written dependencies, in the schema's order
    pub relations: Vec<RelationFds>,
    pub unchecked: Vec<Unchecked>,
}

/// The dependencies that follow from a relation's keys: each candidate key determines all columns.
/// The FDs a relationship type's own relation gets from its keys, as text (for its *Element* pane).
pub fn implied_of_relationship(doc: &Document, id: &str) -> Vec<String> {
    let schema = transform(doc, &Settings::default(), &Overrides::new());
    schema
        .relations()
        .find(|r| r.kind == crate::relational::RelationKind::Relationship && r.sources.contains(id))
        .map(|r| {
            let order: Vec<String> = r.columns.iter().map(|c| c.name.clone()).collect();
            implied(r).iter().map(|d| d.text(&order)).collect()
        })
        .unwrap_or_default()
}

pub fn implied(rel: &Relation) -> Vec<Dep> {
    let all: Cols = rel.columns.iter().map(|c| c.name.clone()).collect();
    let mut keys: Vec<Cols> = Vec::new();
    let pk: Cols = rel.columns.iter().filter(|c| c.pk).map(|c| c.name.clone()).collect();
    if !pk.is_empty() {
        keys.push(pk);
    }
    for u in &rel.uniques {
        keys.push(u.iter().cloned().collect());
    }
    let mut groups: HashMap<&str, Cols> = HashMap::new();
    for c in &rel.columns {
        if let Some(g) = &c.group {
            groups.entry(g.as_str()).or_default().insert(c.name.clone());
        }
    }
    let mut groups: Vec<Cols> = groups.into_values().collect();
    groups.sort();
    keys.extend(groups);
    let mut out: Vec<Dep> = Vec::new();
    for k in keys {
        let rest: Cols = all.difference(&k).cloned().collect();
        if !rest.is_empty() && !out.iter().any(|d| d.lhs == k) {
            out.push(Dep { lhs: k, rhs: rest });
        }
    }
    out
}

/// The column of `rel` that holds attribute `r` (for a side of a relationship type that takes part
/// with the same entity type twice, the one of that side's role).
/// A recursive relationship type folded into its entity type's relation: the side whose role no column
/// has is the relation's own key (a column without a role).
fn column_of<'a>(rel: &'a Relation, r: &Ref, role: Option<&str>) -> Option<&'a str> {
    let holds = |c: &&crate::relational::Column| {
        [&c.source, &c.merged]
            .into_iter()
            .flatten()
            .any(|s| s.owner == r.owner && norm(&s.name) == norm(&r.name))
    };
    let mut cols = rel.columns.iter().filter(holds);
    match role {
        None => cols.next(),
        Some(ro) => {
            let all: Vec<_> = cols.collect();
            all.iter()
                .find(|c| norm(&c.role) == norm(ro))
                .or_else(|| all.iter().find(|c| c.role.is_empty()))
                .copied()
        }
    }
    .map(|c| c.name.as_str())
}

/// The written dependencies of the diagram on the relations of `schema`, analysed.
pub fn report(doc: &Document, schema: &Schema) -> Report {
    let mut out = Report::default();
    let relations: Vec<&Relation> = schema.relations().collect();
    let mut on: HashMap<usize, Vec<Written>> = HashMap::new();
    for c in crate::fd::check_all(doc).into_iter().filter(crate::fd::Checked::valid) {
        if c.trivial() {
            continue;
        }
        let sides = crate::cardinality::relationship_sides(doc, &c.fd.node);
        let role =
            |r: &Ref| r.side.and_then(|i| sides.get(i)).map(|s| crate::latex_text::plain_text(&s.role));
        let map = |rel: &Relation, refs: &[Ref]| -> Option<Cols> {
            refs.iter().map(|r| column_of(rel, r, role(r).as_deref()).map(str::to_string)).collect()
        };
        // its own element's relations first
        let mut order: Vec<usize> = (0..relations.len()).collect();
        order.sort_by_key(|i| relations.get(*i).is_none_or(|r| !r.sources.contains(&c.fd.node)));
        let found = order.into_iter().find_map(|i| {
            let rel = *relations.get(i)?;
            Some((i, map(rel, &c.lhs)?, map(rel, &c.rhs)?))
        });
        match found {
            Some((i, lhs, rhs)) => on.entry(i).or_default().push(Written {
                fd: c.key,
                node: c.fd.node.clone(),
                dep: Dep { lhs, rhs },
                unenforced: false,
            }),
            None => {
                // the relation that holds most of it (its own element's first)
                let refs: Vec<&Ref> = c.lhs.iter().chain(&c.rhs).collect();
                let held = |rel: &Relation| {
                    refs.iter().filter(|r| column_of(rel, r, role(r).as_deref()).is_some()).count()
                };
                // the first of those that hold most
                let score = |rel: &Relation| (held(rel), rel.sources.contains(&c.fd.node));
                let best = relations
                    .iter()
                    .copied()
                    .fold(None::<&Relation>, |b, rel| match b {
                        Some(x) if score(x) >= score(rel) => Some(x),
                        _ => Some(rel),
                    })
                    .filter(|rel| held(rel) > 0);
                let reason = match best {
                    Some(rel) => {
                        let mut missing: Vec<String> = Vec::new();
                        for r in refs.iter().filter(|r| column_of(rel, r, role(r).as_deref()).is_none()) {
                            if !missing.contains(&r.name) {
                                missing.push(r.name.clone());
                            }
                        }
                        let key: Vec<&str> =
                            rel.columns.iter().filter(|c| c.pk).map(|c| c.name.as_str()).collect();
                        format!(
                            "{} isn't a column of {}, which holds the rest (its key: {})",
                            missing.join(", "),
                            rel.name,
                            key.join(", ")
                        )
                    }
                    None => "none of its names is stored in a relation".to_string(),
                };
                out.unchecked.push(Unchecked { fd: c.key, node: c.fd.node.clone(), reason });
            }
        }
    }
    for (i, rel) in relations.iter().enumerate() {
        let Some(mut written) = on.remove(&i) else { continue };
        let all: Cols = rel.columns.iter().map(|c| c.name.clone()).collect();
        let implied = implied(rel);
        for w in &mut written {
            w.unenforced = !w.dep.rhs.is_subset(&closure(&w.dep.lhs, &implied));
        }
        let deps: Vec<Dep> = implied.iter().cloned().chain(written.iter().map(|w| w.dep.clone())).collect();
        out.relations.push(RelationFds {
            relation: rel.name.clone(),
            columns: rel.columns.iter().map(|c| c.name.clone()).collect(),
            written,
            implied,
            analysis: analyse(&all, &deps),
        });
    }
    out
}

/// The report for a diagram as the Problems pane sees it (the schema with its stored choices); empty
/// without FDs.
pub fn report_of(doc: &Document) -> Report {
    if crate::fd::check_all(doc).is_empty() {
        return Report::default();
    }
    report(doc, &transform(doc, &Settings::default(), &Overrides::new()))
}

// -- the whole schema decomposed (F12) ---------------------------------------------------------------

/// How the whole schema is decomposed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decompose {
    Bcnf,
    Synthesis3nf,
}

/// A relation of the schema as decomposed.
#[derive(Clone, Debug, PartialEq)]
pub struct Decomposed {
    pub relation: String,
    pub decomposition: Decomposition,
    /// the names of the relations it became, the one keeping the name first
    pub into: Vec<String>,
}

/// The schema with every relation that has written dependencies decomposed (the others are in BCNF by
/// their keys alone), in the code names and in the drawn ones alike; what became of each.
pub fn decompose_schema(schema: &Schema, report: &Report, how: Decompose) -> (Schema, Vec<Decomposed>) {
    let mut out = schema.clone();
    let mut rows = Vec::new();
    // (position in `relations`, pieces as column indexes, the main piece first)
    let mut plans: Vec<(usize, Pieces)> = Vec::new();
    for (pos, rel) in schema.relations().enumerate() {
        let Some(r) = report.relations.iter().find(|r| r.relation == rel.name) else { continue };
        let all: Cols = r.columns.iter().cloned().collect();
        let deps = r.deps();
        let d = match how {
            Decompose::Bcnf => bcnf_decomposition(&all, &deps, &r.columns),
            Decompose::Synthesis3nf => synthesis_3nf(&all, &deps, &r.columns),
        };
        if d.pieces.len() < 2 {
            rows.push(Decomposed {
                relation: rel.name.clone(),
                decomposition: d,
                into: vec![rel.name.clone()],
            });
            continue;
        }
        let index = |c: &String| rel.columns.iter().position(|x| x.name == *c);
        let mut pieces: Pieces = d
            .pieces
            .iter()
            .map(|p| {
                let mut cols: Vec<usize> = p.cols.iter().filter_map(index).collect();
                cols.sort_unstable();
                (cols, p.key.iter().filter_map(index).collect())
            })
            .collect();
        // the piece with a key of the whole relation keeps its name (the primary key's, if one has it)
        let pk: Vec<usize> = rel.columns.iter().enumerate().filter(|(_, c)| c.pk).map(|(i, _)| i).collect();
        let whole = |cols: &Vec<usize>| {
            let names: Cols =
                cols.iter().filter_map(|i| rel.columns.get(*i)).map(|c| c.name.clone()).collect();
            all.is_subset(&closure(&names, &deps))
        };
        let main = pieces
            .iter()
            .position(|(c, _)| pk.iter().all(|i| c.contains(i)))
            .or_else(|| pieces.iter().position(|(c, _)| whole(c)))
            .unwrap_or(0);
        let first = pieces.remove(main);
        pieces.insert(0, first);
        plans.push((pos, pieces));
        rows.push(Decomposed { relation: rel.name.clone(), decomposition: d, into: vec![] });
    }
    apply_pieces(&mut out, &plans);
    if let Some(drawn) = out.drawn.as_deref_mut() {
        apply_pieces(drawn, &plans);
    }
    // the names, from the code schema
    for (pos, pieces) in &plans {
        let Some(rel) = schema.relations().nth(*pos) else { continue };
        let names: Vec<String> = (0..pieces.len()).map(|i| piece_name(rel, pieces, i)).collect();
        if let Some(row) = rows.iter_mut().find(|r| r.relation == rel.name) {
            row.into = names;
        }
    }
    (out, rows)
}

/// A relation's pieces as column indexes: (columns, key).
type Pieces = Vec<(Vec<usize>, Vec<usize>)>;

/// The name of piece `i` of relation `rel`: the relation's for the first, else with its key.
fn piece_name(rel: &Relation, pieces: &[(Vec<usize>, Vec<usize>)], i: usize) -> String {
    if i == 0 {
        return rel.name.clone();
    }
    let key: Vec<&str> = pieces
        .get(i)
        .map(|(_, k)| k.iter().filter_map(|j| rel.columns.get(*j)).map(|c| c.name.as_str()).collect())
        .unwrap_or_default();
    format!("{}_{}", rel.name, key.join("_"))
}

/// Replaces each planned relation by its pieces: the first keeps the relation's place (so foreign keys
/// to it stay), the others follow it; a piece holding another's key refers to it.
fn apply_pieces(schema: &mut Schema, plans: &[(usize, Pieces)]) {
    use crate::relational::{ForeignKey, TableId};
    let ids: Vec<TableId> = schema.relations.clone();
    let mut inserted = 0;
    for (pos, pieces) in plans {
        let Some(&id) = ids.get(*pos) else { continue };
        let Some(rel) = schema.table(id).cloned() else { continue };
        let names: Vec<String> = (0..pieces.len()).map(|i| piece_name(&rel, pieces, i)).collect();
        let mut new_ids: Vec<TableId> = Vec::new();
        for (i, _) in pieces.iter().enumerate() {
            if i == 0 {
                new_ids.push(id);
            } else {
                new_ids.push(TableId(schema.tables.len()));
                schema.tables.push(rel.clone());
            }
        }
        for (i, (cols, key)) in pieces.iter().enumerate() {
            let mut r = rel.clone();
            r.name = names.get(i).cloned().unwrap_or_default();
            r.columns = cols
                .iter()
                .filter_map(|j| {
                    rel.columns.get(*j).cloned().map(|mut c| {
                        c.pk = key.contains(j);
                        if c.pk {
                            c.nullable = false;
                        }
                        c
                    })
                })
                .collect();
            let has = |c: &String| r.columns.iter().any(|x| x.name == *c);
            r.fks = rel.fks.iter().filter(|fk| fk.columns.iter().all(has)).cloned().collect();
            r.uniques = rel.uniques.iter().filter(|u| u.iter().all(has)).cloned().collect();
            // references to the other pieces whose key it holds
            for (j, (_, k)) in pieces.iter().enumerate() {
                if j == i || j == 0 || k.is_empty() || !k.iter().all(|x| cols.contains(x)) || key == k {
                    continue;
                }
                let names: Vec<String> =
                    k.iter().filter_map(|x| rel.columns.get(*x)).map(|c| c.name.clone()).collect();
                if let Some(&target) = new_ids.get(j) {
                    r.fks.push(ForeignKey {
                        columns: names.clone(),
                        table: target,
                        ref_columns: names,
                        cascade: false,
                        reason: "normalisation".into(),
                    });
                }
            }
            if let Some(t) = new_ids.get(i).and_then(|tid| schema.tables.get_mut(tid.0)) {
                *t = r;
            }
        }
        let at = pos + inserted + 1;
        for (k, tid) in new_ids.iter().skip(1).enumerate() {
            schema.relations.insert(at + k, *tid);
        }
        inserted += new_ids.len().saturating_sub(1);
    }
}
