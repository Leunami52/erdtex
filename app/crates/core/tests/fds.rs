//! Functional dependencies: the file format, the names, the checks, renaming (ROADMAP_FD.md, Milestone 1).

use diagram_core::document::{Document, Kind};
use diagram_core::fd::{Meaning, check_all, scope};
use diagram_core::model::Body;
use diagram_core::rules::check;

fn er(text: &str) -> Document {
    Document::parse(text, Kind::Er).unwrap()
}

const COMPANY: &str = r"\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City, address{street, town}, \{Phone\}, /age = {2026 - born}, born}
\fd{e}{Zip -> City}
\entity{p}(8,0){Project}
\attributes{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{m}
\attributes{w}{Hours}
\fd{w}{EmpNo, ProjNo -> Hours}
";

fn rules_of(doc: &Document) -> Vec<(&'static str, String)> {
    check(doc)
        .into_iter()
        .filter(|p| p.rule.starts_with("ER-4") || p.rule == "GSM-13")
        .map(|p| (p.rule, p.message))
        .collect()
}

#[test]
fn written_back_exactly_and_canonically() {
    let d = er(COMPANY);
    assert_eq!(d.to_text(), COMPANY);
    let fds: Vec<String> = d
        .elements
        .iter()
        .filter_map(|e| match &e.body {
            Body::Fd(_) => Some(e.to_tex()),
            _ => None,
        })
        .collect();
    assert_eq!(fds, [r"\fd{e}{Zip -> City}", r"\fd{w}{EmpNo, ProjNo -> Hours}"]);
    let d = er(r"\entity{e}(0,0){E}\attributes{e}{*A, B}\fd{e}{ A ,B→ B }");
    let f = d
        .elements
        .iter()
        .find_map(|e| match &e.body {
            Body::Fd(f) => Some(f.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        (f.lhs.clone(), f.rhs.clone(), f.text()),
        (vec!["A".to_string(), "B".into()], vec!["B".to_string()], "A, B -> B".into())
    );
}

#[test]
fn names_of_entity_and_relationship_types() {
    let d = er(COMPANY);
    let e = scope(&d, "e").unwrap();
    assert!(matches!(e.resolve("zip"), Meaning::Attrs(r) if r.len() == 1), "case ignored");
    assert!(
        matches!(e.resolve("address"), Meaning::Attrs(r) if r.len() == 2),
        "a composite stands for its parts"
    );
    assert_eq!(e.resolve("Phone"), Meaning::Excluded("multi-valued"));
    assert_eq!(e.resolve("age"), Meaning::Excluded("derived"));
    assert_eq!(e.resolve("Hours"), Meaning::Unknown);
    let w = scope(&d, "w").unwrap();
    for n in ["Hours", "EmpNo", "Employee.EmpNo", "Project.ProjNo"] {
        assert!(matches!(w.resolve(n), Meaning::Attrs(_)), "{n}");
    }
    assert_eq!(w.resolve("Name"), Meaning::Unknown, "only the participants' keys");
    assert!(
        scope(&d, "p").is_some()
            && scope(&er(r"\entity{e}(0,0){E}\attribute[of=e]{a}(1,1){A}"), "a").is_none()
    );
}

#[test]
fn same_key_name_on_two_sides_is_ambiguous() {
    let d = er(r"\entity{a}(0,0){A}\attributes{a}{*No}\entity{b}(8,0){B}\attributes{b}{*No}
\relationship{r}(4,0){r}\link{a}{r}{n}\link{r}{b}{m}\attributes{r}{X}\fd{r}{No -> X}");
    let probs = rules_of(&d);
    assert!(probs.iter().any(|(r, m)| *r == "ER-46" && m.contains("A.No or B.No")), "{probs:?}");
    let d = er(&d.to_text().replace(r"\fd{r}{No -> X}", r"\fd{r}{A.No, B.No -> X}"));
    assert!(rules_of(&d).is_empty(), "{:?}", rules_of(&d));
}

#[test]
fn inherited_keys_and_owners_keys() {
    let d = er(r"\entity{p}(0,0){Person}\attributes{p}{*PID, Name}
\entity{s}(0,-4){Student}\attributes{s}{MatNo, Major}\isa{i}(0,-2){p}{}\link{s}{i}
\fd{s}{PID -> MatNo}
\entity[weak]{r}(6,0){Room}\attributes{r}{*No, Size}\entity{b}(12,0){Building}\attributes{b}{*BNo}
\relationship[weak]{in}(9,0){in}\link[double]{r}{in}{n}\link{in}{b}{1}
\fd{r}{BNo, No -> Size}");
    let probs = rules_of(&d);
    assert!(probs.is_empty(), "{probs:?}");
    assert_eq!(scope(&d, "s").unwrap().resolve("Name"), Meaning::Unknown, "inherited: only the key");
}

#[test]
fn the_checks() {
    let d = er(r"\entity{e}(0,0){E}\attributes{e}{*A, B, C, \{M\}}
\fd{e}{A, B -> A}
\fd{e}{X -> B}
\fd{e}{B, X -> C}
\fd{e}{M -> B}
\fd{e}{B C}
\fd{nobody}{A -> B}");
    let probs = rules_of(&d);
    let has = |rule: &str, part: &str| probs.iter().any(|(r, m)| *r == rule && m.contains(part));
    assert!(has("ER-47", "trivial"), "{probs:?}");
    assert!(has("ER-46", "'X'"), "{probs:?}");
    assert!(has("ER-45", "multi-valued attribute 'M'"), "{probs:?}");
    assert!(has("ER-48", "has no ->"), "{probs:?}");
    assert!(has("ER-48", "unknown element"), "{probs:?}");
    // the fixes: a name goes where both sides keep one, else the FD
    let all = check(&d);
    let fix = |part: &str| {
        all.iter().find(|p| p.message.contains(part)).and_then(|p| p.fix.clone()).map(|f| f.title)
    };
    assert_eq!(fix("'X', which").as_deref(), Some("Remove the FD X -> B"));
    let p = all.iter().find(|p| p.message.starts_with("the FD B, X -> C")).unwrap();
    assert_eq!(p.fix.as_ref().unwrap().title, "Remove 'X' from the FD");
    let mut d2 = d.clone();
    p.fix.as_ref().unwrap().apply(&mut d2, p.element);
    assert!(d2.to_text().contains(r"\fd{e}{B -> C}"), "{}", d2.to_text());
    assert_eq!(check_all(&d).len(), 6);
}

#[test]
fn follow_their_element() {
    let mut d = er(COMPANY);
    let k = d.by_id("e").unwrap().key;
    d.rename(k, "emp").unwrap();
    assert!(d.to_text().contains(r"\fd{emp}{Zip -> City}"));
    d.remove(d.by_id("emp").unwrap().key);
    assert!(!d.to_text().contains(r"\fd{emp}"));
    assert!(d.to_text().contains(r"\fd{w}"));
}

#[test]
fn gsm_names() {
    let d = Document::parse(
        r"\abstract{p}(0,0){Person}\representable{z}(4,0){Zip}\representable{c}(4,2){City}
\attribute{p}{z}{lives at}\attribute{p}{c}{}
\fd{p}{lives at -> City}
\fd{p}{Zip -> Nothing}",
        Kind::Gsm,
    )
    .unwrap();
    let probs = rules_of(&d);
    assert_eq!(probs.len(), 1, "{probs:?}");
    assert!(probs[0].0 == "GSM-13" && probs[0].1.contains("'Nothing'"));
}

mod renaming {
    use super::*;
    use diagram_core::editor::Editor;
    use diagram_core::panel;
    use diagram_core::session::Session;

    fn editor(src: &str, kind: Kind) -> Editor {
        Editor::new(Session::new(Document::parse(src, kind).unwrap()))
    }

    fn select(ed: &mut Editor, id: &str) {
        let key = ed.doc().by_id(id).unwrap().key;
        ed.set_selection(vec![key]);
        panel::form(ed);
    }

    /// The attribute list of `id` (its table's fields belong to it).
    fn select_list(ed: &mut Editor, id: &str) {
        let key = ed
            .doc()
            .elements
            .iter()
            .find(|e| matches!(&e.body, Body::Attributes(t) if t.node == id))
            .unwrap()
            .key;
        ed.set_selection(vec![key]);
        panel::form(ed);
    }

    #[test]
    fn in_the_attribute_table_with_its_fds_in_one_step() {
        let mut ed = editor(COMPANY, Kind::Er);
        select_list(&mut ed, "e");
        panel::set(&mut ed, "attr.name.0", "Emp no", true); // the key, named in w's FD
        panel::set(&mut ed, "attr.name.2", "Postcode", true);
        let t = ed.session().text();
        assert!(t.contains(r"\fd{e}{Postcode -> City}"), "{t}");
        assert!(t.contains(r"\fd{w}{Emp no, ProjNo -> Hours}"), "a participant's key too: {t}");
        ed.undo();
        assert!(ed.session().text().contains(r"\fd{e}{Zip -> City}"), "one step with the list");
    }

    #[test]
    fn qualified_names_keep_their_qualifier() {
        let src =
            COMPANY.replace(r"\fd{w}{EmpNo, ProjNo -> Hours}", r"\fd{w}{Employee.EmpNo, ProjNo -> Hours}");
        let mut ed = editor(&src, Kind::Er);
        select_list(&mut ed, "e");
        panel::set(&mut ed, "attr.name.0", "No", true);
        assert!(
            ed.session().text().contains(r"\fd{w}{Employee.No, ProjNo -> Hours}"),
            "{}",
            ed.session().text()
        );
    }

    #[test]
    fn deleting_a_row_renames_nothing() {
        let mut ed = editor(COMPANY, Kind::Er);
        select_list(&mut ed, "e");
        panel::set(&mut ed, "attr.name.1", "", true); // Name goes; Zip moves up a row
        let t = ed.session().text();
        assert!(t.contains(r"\fd{e}{Zip -> City}"), "{t}");
    }

    #[test]
    fn chen_attributes_and_gsm_lines() {
        let mut ed = editor(
            r"\entity{e}(0,0){E}\attribute[of=e,key]{a}(2,2){A}\attribute[of=e]{b}(2,3){B}
\fd{e}{B -> A}",
            Kind::Er,
        );
        select(&mut ed, "b");
        panel::set(&mut ed, "label", "Beta", true);
        assert!(ed.session().text().contains(r"\fd{e}{Beta -> A}"), "{}", ed.session().text());
        let mut ed = editor(
            r"\abstract{p}(0,0){Person}\representable{z}(4,0){Zip}\representable{c}(4,2){City}
\attribute{p}{z}{lives at}\attribute{p}{c}{}
\fd{p}{lives at -> City}",
            Kind::Gsm,
        );
        let line = ed.doc().elements.iter().find(|e| e.to_tex().contains("lives at")).unwrap().key;
        ed.set_selection(vec![line]);
        panel::form(&mut ed);
        panel::set(&mut ed, "label", "home", true);
        assert!(ed.session().text().contains(r"\fd{p}{home -> City}"), "{}", ed.session().text());
    }

    fn fd_field(ed: &mut Editor) -> panel::FdField {
        let f = panel::form(ed);
        match f.rows.into_iter().find(|r| r.id == "fds").map(|r| r.field) {
            Some(panel::Field::Fds(x)) => x,
            other => panic!("no FD field: {other:?}"),
        }
    }

    #[test]
    fn the_pane_adds_edits_and_removes() {
        let mut ed = editor(COMPANY, Kind::Er);
        select(&mut ed, "e");
        let f = fd_field(&mut ed);
        assert_eq!(f.rows.len(), 1);
        assert_eq!(f.implied, ["EmpNo -> Name, Zip, City, address, born"]);
        assert!(f.names.contains(&"Zip".to_string()) && !f.names.contains(&"Phone".to_string()));
        panel::set(&mut ed, "fd.add", "Name -> Bogus", true);
        let t = ed.session().text();
        assert!(t.contains("\\fd{e}{Zip -> City}\n\\fd{e}{Name -> Bogus}\n"), "after the element's FDs: {t}");
        let f = fd_field(&mut ed);
        let new = f.rows.iter().find(|r| r.text == "Name -> Bogus").unwrap();
        assert_eq!(new.bad, ["Bogus"]);
        panel::set(&mut ed, &format!("fd.{}", new.key), "Name→City", true);
        assert!(ed.session().text().contains("\\fd{e}{Name -> City}"), "{}", ed.session().text());
        panel::set(&mut ed, &format!("fd.remove.{}", new.key), "", true);
        assert!(!ed.session().text().contains("Name -> City"));
        ed.undo();
        assert!(ed.session().text().contains("Name -> City"), "each change one step");
        let k = fd_field(&mut ed).rows[0].key;
        panel::set(&mut ed, &format!("fd.{k}"), "  ", true);
        assert!(!ed.session().text().contains("Zip -> City"), "emptied: removed");
    }

    #[test]
    fn relationship_and_gsm_elements_have_the_section_lines_dont() {
        let mut ed = editor(COMPANY, Kind::Er);
        select(&mut ed, "w");
        assert_eq!(fd_field(&mut ed).rows.len(), 1);
        let line = ed.doc().elements.iter().find(|e| e.to_tex().starts_with("\\link")).unwrap().key;
        ed.set_selection(vec![line]);
        assert!(panel::form(&mut ed).rows.iter().all(|r| r.id != "fds"));
        let mut ed = editor(r"\abstract{p}(0,0){Person}", Kind::Gsm);
        select(&mut ed, "p");
        panel::set(&mut ed, "fd.add", "a -> b", true);
        assert!(ed.session().text().contains("\\fd{p}{a -> b}"));
    }
}

#[test]
fn gsm_to_er_carries_fds_over() {
    use diagram_core::gsm2er::{ConversionSettings, convert};
    let gsm = Document::parse(
        r"\abstract{p}(0,0){Person}\representable{z}(4,0){Zip}\representable{c}(4,2){City}
\representable{ph}(4,-2){Phone}\representable{n}(-4,0){PNo}
\attribute{p}{n}{has}\attribute{p}{z}{}\attribute{p}{c}{}\multiattribute{p}{ph}{}
\fd{p}{Zip -> City}
\fd{p}{Phone -> Zip}",
        Kind::Gsm,
    )
    .unwrap();
    let c = convert(&gsm, &ConversionSettings::default(), None).unwrap();
    let text = c.doc.to_text();
    let fds: Vec<&str> = text.lines().filter(|l| l.starts_with(r"\fd")).collect();
    assert_eq!(fds, [r"\fd{p}{Zip -> City}"], "{text}");
    assert!(
        c.report
            .iter()
            .any(|r| r.contains("Phone -> Zip") && r.contains("'Phone' became no single-valued attribute")),
        "{:?}",
        c.report
    );
    assert!(rules_of(&c.doc).is_empty(), "{:?}", rules_of(&c.doc));
}

mod properties {
    use super::*;
    use proptest::prelude::*;

    fn name() -> impl Strategy<Value = String> {
        "[A-Za-z][A-Za-z0-9 ]{0,8}[A-Za-z0-9]|[A-Za-z]".prop_map(|s| s)
    }

    proptest! {
        /// Any FD is written back exactly as read, and its canonical form means the same FD.
        #[test]
        fn read_and_written_back(lhs in prop::collection::vec(name(), 0..4), rhs in prop::collection::vec(name(), 0..4),
                                 arrow in prop::sample::select(vec!["->", " -> ", "→", " → ", ""]), spaces in "[ ]{0,2}") {
            let text = format!("{spaces}{}{arrow}{}{spaces}", lhs.join(","), rhs.join(" , "));
            let src = format!("\\entity{{e}}(0,0){{E}}\n\\fd{{e}}{{{text}}}\n");
            let d = er(&src);
            prop_assert_eq!(d.to_text(), src.clone());
            let Some(Body::Fd(f)) = d.elements.get(1).map(|e| e.body.clone()) else { panic!("no FD in {src}") };
            let again = er(&format!("\\entity{{e}}(0,0){{E}}\n{}\n", Body::Fd(f.clone()).to_tex()));
            let Some(Body::Fd(g)) = again.elements.get(1).map(|e| e.body.clone()) else { panic!() };
            prop_assert_eq!((f.lhs, f.rhs, f.arrow || !arrow.is_empty()), (g.lhs, g.rhs, g.arrow || !arrow.is_empty()));
            // checking never panics
            let _ = check(&d);
        }
    }
}
