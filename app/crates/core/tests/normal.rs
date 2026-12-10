//! Normal forms: the algorithms, and the diagram's FDs on the relations (ROADMAP_FD.md, Milestone 2).

use std::collections::BTreeSet;

use diagram_core::document::{Document, Kind};
use diagram_core::normal::{
    Cols, Dep, NormalForm, Piece, analyse, bcnf_decomposition, candidate_keys, closure, is_superkey,
    minimal_cover, preserved, report_of, synthesis_3nf,
};

fn cols(s: &str) -> Cols {
    s.split_whitespace().map(str::to_string).collect()
}

fn dep(l: &str, r: &str) -> Dep {
    Dep { lhs: cols(l), rhs: cols(r) }
}

#[test]
fn closure_and_keys() {
    let f = [dep("A", "B"), dep("B", "C"), dep("C D", "E")];
    assert_eq!(closure(&cols("A"), &f), cols("A B C"));
    assert_eq!(closure(&cols("A D"), &f), cols("A B C D E"));
    let (keys, complete) = candidate_keys(&cols("A B C D E"), &f);
    assert!(complete);
    assert_eq!(keys, [cols("A D")]);
    // two keys: street and city, or street and zip
    let f = [dep("Street City", "Zip"), dep("Zip", "City")];
    let (keys, _) = candidate_keys(&cols("Street City Zip"), &f);
    assert_eq!(keys.into_iter().collect::<BTreeSet<_>>(), [cols("Street City"), cols("Street Zip")].into());
}

#[test]
fn minimal_cover_removes_what_is_extraneous_and_redundant() {
    let f = [dep("A", "B C"), dep("B", "C"), dep("A", "B"), dep("A B", "C")];
    assert_eq!(minimal_cover(&f), [dep("A", "B"), dep("B", "C")]);
    let f = [dep("A B", "C"), dep("A", "B")];
    assert_eq!(minimal_cover(&f), [dep("A", "B C")], "B is extraneous in A B -> C");
}

#[test]
fn the_normal_forms_and_what_breaks_the_next() {
    let all = cols("EmpNo ProjNo Hours EmpName");
    let a = analyse(&all, &[dep("EmpNo ProjNo", "Hours EmpName"), dep("EmpNo", "EmpName")]);
    assert_eq!((a.form, a.breaking.clone()), (NormalForm::First, vec![dep("EmpNo", "EmpName")]));
    let all = cols("EmpNo Name Zip City");
    let a = analyse(&all, &[dep("EmpNo", "Name Zip City"), dep("Zip", "City")]);
    assert_eq!((a.form, a.breaking.clone()), (NormalForm::Second, vec![dep("Zip", "City")]));
    let all = cols("Street City Zip");
    let a = analyse(&all, &[dep("Street City", "Zip"), dep("Zip", "City")]);
    assert_eq!((a.form, a.breaking.clone()), (NormalForm::Third, vec![dep("Zip", "City")]));
    let a = analyse(&all, &[dep("Street City", "Zip")]);
    assert_eq!((a.form, a.breaking.len()), (NormalForm::Bcnf, 0));
}

fn er(text: &str) -> Document {
    Document::parse(text, Kind::Er).unwrap()
}

#[test]
fn an_entity_type_in_2nf_not_3nf() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}
\entity{d}(0,-4){Department}
\attributes{d}{*DeptNo}
\relationship{b}(0,-2){belongs}
\link{e}{b}{n}
\link{b}{d}{1}");
    let r = report_of(&d);
    assert!(r.unchecked.is_empty(), "{:?}", r.unchecked);
    let [rel] = r.relations.as_slice() else { panic!("{r:?}") };
    assert_eq!(rel.relation, "Employee");
    assert!(
        rel.columns.contains(&"DeptNo".to_string()),
        "the folded relationship's key is there: {:?}",
        rel.columns
    );
    assert_eq!(rel.analysis.form, NormalForm::Second);
    assert_eq!(rel.analysis.breaking, [dep("Zip", "City")]);
    assert!(rel.written[0].unenforced, "a key doesn't enforce it");
}

#[test]
fn a_relationship_type_in_1nf() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{n}
\attributes{w}{Hours, EmpName}
\fd{w}{Employee.EmpNo -> EmpName}");
    let r = report_of(&d);
    let rel = r.relations.iter().find(|x| x.relation.contains("worksOn")).unwrap_or_else(|| panic!("{r:?}"));
    assert_eq!(rel.analysis.form, NormalForm::First);
    assert_eq!(rel.analysis.breaking, [dep("EmpNo", "EmpName")]);
}

#[test]
fn an_entity_type_in_3nf_not_bcnf() {
    let d = er(r"\entity{a}(0,0){Address}
\attributes{a}{*Street, *City, Zip}
\fd{a}{Zip -> City}");
    let r = report_of(&d);
    let a = &r.relations[0].analysis;
    assert_eq!((a.form, a.breaking.clone()), (NormalForm::Third, vec![dep("Zip", "City")]));
    assert_eq!(a.keys.len(), 2);
}

#[test]
fn a_key_fd_is_enforced_and_keeps_bcnf() {
    let d = er(r"\entity{c}(0,0){Course}
\attributes{c}{*No, +Title, Term}
\fd{c}{Title -> Term}");
    let r = report_of(&d);
    let rel = &r.relations[0];
    assert!(!rel.written[0].unenforced, "Title is unique: a key");
    assert_eq!(rel.analysis.form, NormalForm::Bcnf);
}

#[test]
fn split_across_relations_is_unchecked() {
    // a generalisation stored in separate relations: the subtype's FD names only what it holds
    let d = er(r"\entity{p}(0,0){Person}\attributes{p}{*PID, Name}
\entity{s}(0,-4){Student}\attributes{s}{MatNo}\isa{i}(0,-2){p}{}\link{s}{i}
\fd{s}{PID -> MatNo}");
    let r = report_of(&d);
    assert!(r.unchecked.is_empty(), "{:?}", r.unchecked);
    assert!(report_of(&er(r"\entity{e}(0,0){E}\attributes{e}{*A}")).relations.is_empty(), "no FDs: nothing");
}

/// The chase: the pieces join back to exactly the relation (no spurious rows).
fn lossless(all: &Cols, pieces: &[Piece], deps: &[Dep]) -> bool {
    let cols: Vec<&String> = all.iter().collect();
    // a row per piece: 0 where the piece holds the column (the same value), else a value of its own
    let mut rows: Vec<Vec<usize>> = pieces
        .iter()
        .enumerate()
        .map(|(i, p)| {
            cols.iter()
                .enumerate()
                .map(|(j, c)| if p.cols.contains(*c) { 0 } else { 1 + i * cols.len() + j })
                .collect()
        })
        .collect();
    let at = |c: &String| cols.iter().position(|x| *x == c).unwrap();
    loop {
        let mut changed = false;
        for d in deps {
            for a in 0..rows.len() {
                for b in 0..rows.len() {
                    if a == b || !d.lhs.iter().all(|c| rows[a][at(c)] == rows[b][at(c)]) {
                        continue;
                    }
                    for c in &d.rhs {
                        let (x, y) = (rows[a][at(c)], rows[b][at(c)]);
                        if x != y {
                            let (keep, drop) = (x.min(y), x.max(y));
                            for r in rows.iter_mut() {
                                for v in r.iter_mut() {
                                    if *v == drop {
                                        *v = keep;
                                    }
                                }
                            }
                            changed = true;
                        }
                    }
                }
            }
        }
        if rows.iter().any(|r| r.iter().all(|v| *v == 0)) {
            return true;
        }
        if !changed {
            return false;
        }
    }
}

#[test]
fn decompositions_by_hand() {
    let all = cols("EmpNo Name Zip City");
    let f = [dep("EmpNo", "Name Zip City"), dep("Zip", "City")];
    let order: Vec<String> = ["EmpNo", "Name", "Zip", "City"].map(String::from).into();
    let b = bcnf_decomposition(&all, &f, &order);
    let mut got: Vec<Cols> = b.pieces.iter().map(|p| p.cols.clone()).collect();
    got.sort();
    assert_eq!(got, [cols("Zip City"), cols("EmpNo Name Zip")]);
    assert!(b.lost.is_empty() && b.steps.len() == 1, "{b:?}");
    let s = synthesis_3nf(&all, &f, &order);
    assert_eq!(
        s.pieces.first().map(|p| p.cols.clone()),
        Some(cols("EmpNo Name Zip")),
        "the key's piece first: {s:?}"
    );
    // BCNF loses Street, City -> Zip; 3NF keeps the relation as it is
    let all = cols("Street City Zip");
    let f = [dep("Street City", "Zip"), dep("Zip", "City")];
    let b = bcnf_decomposition(&all, &f, &[]);
    assert_eq!(b.lost, [dep("City Street", "Zip")], "{b:?}");
    let s = synthesis_3nf(&all, &f, &[]);
    assert_eq!(s.pieces.len(), 1, "{s:?}");
}

mod properties {
    use super::*;
    use proptest::prelude::*;

    fn deps() -> impl Strategy<Value = Vec<Dep>> {
        let col = prop::sample::select(vec!["A", "B", "C", "D", "E", "F"]);
        let side = prop::collection::btree_set(col, 1..3)
            .prop_map(|s| s.into_iter().map(str::to_string).collect::<Cols>());
        prop::collection::vec((side.clone(), side).prop_map(|(lhs, rhs)| Dep { lhs, rhs }), 0..7)
    }

    proptest! {
        #[test]
        fn a_cover_is_equivalent_and_keys_are_minimal_superkeys(f in deps()) {
            let all = cols("A B C D E F");
            let cover = minimal_cover(&f);
            for d in &f {
                prop_assert!(d.rhs.is_subset(&closure(&d.lhs, &cover)), "{d:?} lost in {cover:?}");
            }
            for d in &cover {
                prop_assert!(d.rhs.is_subset(&closure(&d.lhs, &f)), "{d:?} not implied by {f:?}");
            }
            let (keys, complete) = candidate_keys(&all, &f);
            prop_assert!(complete && !keys.is_empty());
            for k in &keys {
                prop_assert!(is_superkey(k, &all, &f));
                for c in k {
                    let mut smaller = k.clone();
                    smaller.remove(c);
                    prop_assert!(!is_superkey(&smaller, &all, &f), "{k:?} isn't minimal");
                }
            }
            let a = analyse(&all, &f);
            prop_assert_eq!(a.form == NormalForm::Bcnf, a.breaking.is_empty());
        }

        #[test]
        fn decompositions_are_lossless_and_3nf_keeps_every_fd(f in deps()) {
            let all = cols("A B C D E F");
            let b = bcnf_decomposition(&all, &f, &[]);
            prop_assert!(lossless(&all, &b.pieces, &f), "BCNF lossy: {b:?}");
            for p in &b.pieces {
                prop_assert!(p.cols.is_subset(&closure(&p.key, &f)), "{p:?}: not its key");
                for x in p.cols.iter().map(|c| [c.clone()].into_iter().collect::<Cols>()) {
                    let c: Cols = closure(&x, &f).intersection(&p.cols).cloned().collect();
                    prop_assert!(c.len() == 1 || c == p.cols, "{p:?} breaks BCNF with {x:?}");
                }
            }
            for d in minimal_cover(&f) {
                prop_assert_eq!(preserved(&d, &b.pieces, &f), !b.lost.iter().any(|l| l.lhs == d.lhs && !l.rhs.is_disjoint(&d.rhs)));
            }
            let s = synthesis_3nf(&all, &f, &[]);
            prop_assert!(lossless(&all, &s.pieces, &f), "3NF lossy: {s:?}");
            for d in &f {
                prop_assert!(preserved(d, &s.pieces, &f), "3NF lost {d:?}: {s:?}");
            }
            for p in &s.pieces {
                // the dependencies that hold within the piece: each subset with what it determines there
                let v: Vec<&String> = p.cols.iter().collect();
                let projected: Vec<Dep> = (1..(1usize << v.len()))
                    .map(|m| v.iter().enumerate().filter(|(i, _)| m & (1 << i) != 0).map(|(_, c)| (*c).clone()).collect::<Cols>())
                    .map(|x| { let rhs = closure(&x, &f).intersection(&p.cols).cloned().collect(); Dep { lhs: x, rhs } })
                    .collect();
                let a = analyse(&p.cols, &projected);
                prop_assert!(a.form >= NormalForm::Third, "{p:?} is in {:?}: {:?}", a.form, a.breaking);
            }
        }
    }
}

#[test]
fn a_relationship_types_implied_fds_come_from_its_relation() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{n}
\attributes{w}{Hours}");
    assert_eq!(diagram_core::fd::implied(&d, "w"), ["EmpNo, ProjNo -> Hours"]);
    let d = er(r"\entity{e}(0,0){Employee}\attributes{e}{*EmpNo}
\entity{x}(8,0){Dept}\attributes{x}{*No}
\relationship{b}(4,0){in}\link{e}{b}{n}\link{b}{x}{1}\attributes{b}{Since}");
    assert!(diagram_core::fd::implied(&d, "b").is_empty(), "folded into Employee");
}

#[test]
fn the_window_shows_the_normal_forms_and_the_unenforced_fds() {
    use diagram_core::rmwindow::{Options, view};
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}
\relationship{r}(4,0){rates}
\attributes{r}{Score, Note}
\link{e}{r}{n}
\fd{r}{Score -> Note}");
    let v = view(&d, &Options::default());
    assert!(v.has_fds);
    let [row] = v.normal.as_slice() else { panic!("{:?}", v.normal) };
    assert_eq!((row.relation.as_str(), row.form, row.next, row.rule), ("Employee", "2NF", "3NF", "NF-5"));
    assert_eq!(row.keys, ["EmpNo"]);
    let fd = d.elements.iter().find(|e| matches!(e.body, diagram_core::model::Body::Fd(_))).unwrap().key;
    assert_eq!(row.written, [("Zip -> City".to_string(), true, "e".to_string(), fd)]);
    assert_eq!(row.breaking, [("Zip -> City".to_string(), Some(fd))], "with the FD to normalise");
    assert_eq!(v.unchecked.len(), 1, "rates has no relation: {:?}", v.unchecked);
    assert!(v.problems.iter().any(|p| p.text.contains("Not enforced by the schema: Zip -> City")));
    assert!(!view(&er(r"\entity{e}(0,0){E}\attributes{e}{*A}"), &Options::default()).has_fds);
}

#[test]
fn the_problems_pane_gives_the_hints() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}");
    let p = diagram_core::rules::check(&d);
    let nf: Vec<_> = p.iter().filter(|x| x.rule.starts_with("NF-")).collect();
    assert_eq!(nf.len(), 1, "{p:?}");
    assert_eq!(nf[0].rule, "NF-5");
    assert!(nf[0].message.contains("Employee is in 2NF, not 3NF: Zip -> City"), "{}", nf[0].message);
}
