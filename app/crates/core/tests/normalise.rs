//! Normalising (ROADMAP_FD.md, Milestone 3): the three cures in the ER diagram, and the cases left to
//! the preview.

use diagram_core::document::{Document, Kind};
use diagram_core::model::{Body, ElementKey};
use diagram_core::normal::report_of;
use diagram_core::normalise::{Cure, apply, plan};
use diagram_core::rules::{Severity, check};

fn er(text: &str) -> Document {
    Document::parse(text, Kind::Er).unwrap()
}

fn fd(doc: &Document, n: usize) -> ElementKey {
    doc.elements.iter().filter(|e| matches!(e.body, Body::Fd(_))).nth(n).expect("an FD").key
}

fn errors(doc: &Document) -> Vec<String> {
    check(doc).iter().filter(|p| p.severity == Severity::Error).map(|p| p.message.clone()).collect()
}

/// The result reads back as written, has no errors, and no relation breaks a normal form any more.
fn sound(d: &Document) -> String {
    let text = d.to_text();
    let again = er(&text);
    assert_eq!(again.to_text(), text);
    assert!(errors(&again).is_empty(), "{:?}\n{text}", errors(&again));
    let r = report_of(&again);
    assert!(r.relations.iter().all(|x| x.analysis.breaking.is_empty()), "{r:?}\n{text}");
    text
}

const EMPLOYEE: &str = r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}";

#[test]
fn an_entity_type_splits_off_the_determinant() {
    let d = er(EMPLOYEE);
    let p = plan(&d, fd(&d, 0), None, None);
    assert_eq!(p.cure, Cure::Split, "{}", p.explanation);
    assert_eq!((p.entity.as_str(), p.relationship.as_str()), ("Zip", "has"));
    assert!(p.explanation.contains("at most one Zip (Zip may be empty)"), "{}", p.explanation);
    let text = sound(p.result.as_ref().unwrap());
    for want in [
        r"\attributes{e}{*EmpNo, Name}",
        r"\attributes{zip}{*Zip, City}",
        r"\link{e}{has}{n}",
        r"\link{has}{zip}{c}",
        r"{Zip}",
    ] {
        assert!(text.contains(want), "{want} in\n{text}");
    }
    assert!(!text.contains(r"\fd"), "the FD is the new key now:\n{text}");
    assert!(p.after.iter().any(|l| l.starts_with("Zip : {(_Zip_, City")), "{:?}", p.after);
    assert_ne!(p.before, p.after);
    // apply does the same
    let mut d2 = d.clone();
    assert!(apply(&mut d2, fd(&d, 0), None, None));
    assert_eq!(d2.to_text(), text);
}

#[test]
fn the_names_are_asked_for_and_checked() {
    let d = er(EMPLOYEE);
    let p = plan(&d, fd(&d, 0), Some("Town"), Some("lives in"));
    let text = p.result.unwrap().to_text();
    assert!(
        text.contains(r"{Town}")
            && text.contains(r"{lives in}")
            && text.contains(r"\attributes{town}{*Zip, City}"),
        "{text}"
    );
    let p = plan(&d, fd(&d, 0), Some("employee"), None);
    assert!(p.result.is_none() && p.error.as_deref().is_some_and(|e| e.contains("already")), "{p:?}");
    let p = plan(&d, fd(&d, 0), Some(" "), None);
    assert!(p.result.is_none() && p.error.is_some());
}

#[test]
fn not_null_and_min_max_decide_the_labels() {
    let d = er(&EMPLOYEE.replace("Zip, City}", "!Zip, City}"));
    let text = plan(&d, fd(&d, 0), None, None).result.unwrap().to_text();
    assert!(text.contains(r"\link{has}{zip}{1}") && text.contains(r"\attributes{zip}{*Zip, City}"), "{text}");
    let d = er(&format!("\\setup{{card notation=minmax}}\n{EMPLOYEE}"));
    let text = sound(plan(&d, fd(&d, 0), None, None).result.as_ref().unwrap());
    assert!(text.contains(r"\link{e}{has}{(0,1)}") && text.contains(r"\link{has}{zip}{(1,*)}"), "{text}");
}

#[test]
fn chen_attributes_and_other_fds_move_along() {
    let d = er(r"\entity{e}(0,0){Employee}
\attribute[key, of=e]{a1}(-2,1.5){EmpNo}
\attribute[of=e]{a2}(0,2){Zip}
\attribute[of=e]{a3}(2,1.5){City}
\attribute[of=e]{a4}(2,-1.5){Region}
\fd{e}{Zip -> City}
\fd{e}{City -> Region}
\fd{e}{Zip -> Region}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert_eq!(p.cure, Cure::Split, "{}", p.explanation);
    let text = p.result.unwrap().to_text();
    assert!(text.contains(r"\attribute[of=zip, key]{a2}"), "{text}");
    assert!(
        text.contains(r"of=zip]{a3}") && text.contains(r"of=zip]{a4}"),
        "Zip -> Region: Region goes too\n{text}"
    );
    assert!(text.contains(r"\fd{zip}{City -> Region}"), "the FD within moves along\n{text}");
    assert!(!text.contains(r"Zip -> "), "those of the determinant go\n{text}");
}

#[test]
fn a_relationship_types_attribute_moves_to_its_participant() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{n}
\attributes{w}{Hours, EmpName}
\fd{w}{EmpNo -> EmpName}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert_eq!(p.cure, Cure::Move, "{}", p.explanation);
    let text = sound(p.result.as_ref().unwrap());
    assert!(
        text.contains(r"\attributes{e}{*EmpNo, EmpName}") && text.contains(r"\attributes{w}{Hours}"),
        "{text}"
    );
    assert!(!text.contains(r"\fd"), "{text}");
}

#[test]
fn a_dependency_between_participants_becomes_a_cardinality() {
    let d = er(r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){leads}
\link{e}{w}{n}
\link{w}{p}{cn}
\attributes{w}{Since}
\fd{w}{EmpNo -> ProjNo}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert_eq!(p.cure, Cure::Cardinality, "{}", p.explanation);
    let text = sound(p.result.as_ref().unwrap());
    assert!(text.contains(r"\link{w}{p}{c}"), "at most one project: {text}");
    assert!(
        p.after.iter().any(|l| l.starts_with("Employee : {(_EmpNo_, ") && l.contains("ProjNo")),
        "{:?}",
        p.after
    );
    let d = er(r"\setup{card notation=minmax}
\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){leads}
\link{e}{w}{(1,*)}
\link{w}{p}{(0,*)}
\fd{w}{EmpNo -> ProjNo}");
    let text = sound(plan(&d, fd(&d, 0), None, None).result.as_ref().unwrap());
    assert!(text.contains(r"\link{e}{w}{(1,1)}"), "each Employee takes part once: {text}");
}

#[test]
fn other_cases_get_the_split_relations_only() {
    let d = er(r"\entity{a}(0,0){Address}
\attributes{a}{*Street, *City, Zip}
\fd{a}{Zip -> City}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert_eq!(p.cure, Cure::None);
    assert!(p.result.is_none() && p.explanation.contains("part of a key"), "{}", p.explanation);
    assert_eq!(p.after, ["Address : {(_Street_, _Zip_)}", "Address_Zip : {(City, _Zip_)}"], "{:?}", p.after);
    // a key already: nothing to do
    let d = er(r"\entity{c}(0,0){Course}
\attributes{c}{*No, +Title, Term}
\fd{c}{Title -> Term}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert!(p.result.is_none() && p.explanation.contains("say it already"), "{}", p.explanation);
    // a key nobody declared: mark it unique
    let d = er(r"\entity{c}(0,0){Course}
\attributes{c}{*No, Title, Term}
\fd{c}{Title -> No}");
    let p = plan(&d, fd(&d, 0), None, None);
    assert!(p.result.is_none() && p.explanation.contains("Mark it unique (+name"), "{}", p.explanation);
}

/// Every explanation reads as one sentence: no doubled spaces from a string broken across lines.
#[test]
fn explanations_have_no_doubled_spaces() {
    for text in [
        r"\entity{e}(0,0){Employee}\attributes{e}{*EmpNo, Zip, City}\fd{e}{Zip -> City}",
        r"\entity{c}(0,0){Course}\attributes{c}{*No, Title, Term}\fd{c}{Title -> No}",
        r"\entity{c}(0,0){Course}\attributes{c}{*No, +Title, Term}\fd{c}{Title -> Term}",
        r"\entity{a}(0,0){Address}\attributes{a}{*Street, *City, Zip}\fd{a}{Zip -> City}",
    ] {
        let d = er(text);
        let p = plan(&d, fd(&d, 0), None, None);
        assert!(!p.explanation.contains("  "), "{}", p.explanation);
    }
}

#[test]
fn the_hint_offers_normalise_but_fix_all_leaves_it() {
    let d = er(EMPLOYEE);
    let p = check(&d);
    let hint = p.iter().find(|x| x.rule == "NF-5").expect("the hint");
    let fix = hint.fix.as_ref().expect("a fix");
    assert_eq!((fix.title.as_str(), fix.normalise()), ("Normalise…", Some(fd(&d, 0))));
    let mut ed = diagram_core::editor::Editor::new(diagram_core::session::Session::new(d.clone()));
    assert_eq!(diagram_core::problems::fix_all(&mut ed, true), 0, "nothing else to fix");
    assert_eq!(ed.doc().to_text(), d.to_text());
}

#[test]
fn the_window_shows_the_schema_decomposed() {
    use diagram_core::rmwindow::{Options, view};
    let d = er(EMPLOYEE);
    let o = |how: &str| Options { decomposition: how.into(), ..Options::default() };
    let v = view(&d, &o("3nf"));
    assert!(v.output.contains("Employee_Zip : {(_Zip_ : string, City : string)}"), "{}", v.output);
    assert!(v.output.contains("Employee.Zip -> Employee_Zip.Zip"), "{}", v.output);
    let [row] = v.decomposed.as_slice() else { panic!("{:?}", v.decomposed) };
    assert_eq!(row.into, ["Employee", "Employee_Zip"]);
    assert!(view(&d, &o("")).decomposed.is_empty());
    let d = er(r"\entity{a}(0,0){Address}
\attributes{a}{*Street, *City, Zip}
\fd{a}{Zip -> City}");
    let v = view(&d, &o("bcnf"));
    assert_eq!(v.decomposed[0].lost, ["Street, City -> Zip"], "{:?}", v.decomposed);
    assert!(v.output.contains("Address_Zip"), "{}", v.output);
    let v = view(&d, &o("3nf"));
    assert_eq!(v.decomposed[0].into, ["Address"], "3NF keeps it whole");
}
