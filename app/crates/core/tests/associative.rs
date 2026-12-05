//! Associative entity types (`\relationship[associative]`): a relationship type that other
//! relationship types take part in.  Their sides, rules, fixes and relational schema.

use diagram_core::associative::{
    associative_refusal, from_weak_form, leave_refusal, to_weak_form, weak_form_refusal,
};
use diagram_core::cardinality::{associative_uses, relationship_sides};
use diagram_core::document::{Document, Kind};
use diagram_core::relational::{Marks, Overrides, Settings, to_text, transform};
use diagram_core::rules::{check, refusal};

fn er(src: &str) -> Document {
    Document::parse(src, Kind::Er).unwrap()
}

/// Employees work on projects; the work uses machines.
const WORKS: &str = r"\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no, Name}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no, Title}
\relationship[associative]{works}(4,0){works on}
\attributes[anchor=north east]{works}{Hours}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship{uses}(4,-2.4){uses}
\entity{mach}(4,-4.6){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{works}{uses}{n}
\link{uses}{mach}{n}
";

fn rules(doc: &Document) -> Vec<String> {
    check(doc).into_iter().map(|p| format!("{} {}", p.rule, p.message)).collect()
}

#[test]
fn the_standard_example_is_clean() {
    let doc = er(WORKS);
    assert!(rules(&doc).is_empty(), "{:?}", rules(&doc));
}

#[test]
fn its_participants_are_its_sides_and_it_is_a_side_of_the_others() {
    let doc = er(WORKS);
    let ids = |rid: &str| relationship_sides(&doc, rid).into_iter().map(|s| s.entity).collect::<Vec<_>>();
    assert_eq!(ids("works"), ["emp", "proj"]);
    assert_eq!(ids("uses"), ["works", "mach"]);
    assert_eq!(associative_uses(&doc, "works"), ["uses"]);
    // the cardinality at its end of the line to `uses` is checked as any other
    let bad = WORKS.replace(r"\link{works}{uses}{n}", r"\link{works}{uses}{q7}");
    assert!(rules(&er(&bad)).iter().any(|r| r.starts_with("ER-1")), "{:?}", rules(&er(&bad)));
}

#[test]
fn written_the_other_way_round_it_is_the_same() {
    let doc = er(&WORKS
        .replace(r"\link{works}{uses}{n}", r"\link{uses}{works}{n}")
        .replace(r"\link{emp}{works}{n}", r"\link{works}{emp}{n}"));
    assert!(rules(&doc).is_empty(), "{:?}", rules(&doc));
}

#[test]
fn two_relationships_linked_get_a_fix_that_makes_one_associative() {
    let plain = er(&WORKS.replace("[associative]", ""));
    let problems = check(&plain);
    let p = problems.iter().find(|p| p.rule == "ER-6").expect("ER-6");
    let fix = p.fix.clone().expect("a fix");
    assert_eq!(fix.title, "Make 'works on' an associative entity type");
    let mut doc = plain.clone();
    fix.apply(&mut doc, p.element);
    assert!(rules(&doc).is_empty(), "{:?}", rules(&doc));
    assert!(doc.to_text().contains(r"\relationship[associative]{works}"), "{}", doc.to_text());
}

#[test]
fn what_is_refused_while_drawing() {
    let doc = er(&WORKS.replace(r"\link{works}{uses}{n}", ""));
    assert_eq!(refusal(&doc, "link", "works", "uses"), None);
    assert_eq!(refusal(&doc, "link", "works", "mach"), None, "a further participant");
    let two = er(&WORKS.replace(r"\relationship{uses}", r"\relationship[associative]{uses}"));
    assert_eq!(refusal(&two, "link", "works", "uses").map(|r| r.0), Some("DRAW-12"));
    let partof = er(&format!("{WORKS}\\partof{{p}}(9,-3)"));
    assert_eq!(refusal(&partof, "link", "p", "works").map(|r| r.0), Some("DRAW-13"));
    let weak = er(&format!("{WORKS}\\relationship[dependency=Id]{{has}}(9,-3){{has}}"));
    assert_eq!(refusal(&weak, "link", "works", "has").map(|r| r.0), Some("DRAW-14"));
    let plain = er(&WORKS.replace("[associative]", "").replace(r"\link{works}{uses}{n}", ""));
    assert_eq!(refusal(&plain, "link", "works", "uses").map(|r| r.0), Some("DRAW-4"));
}

#[test]
fn the_checks_of_its_own() {
    let has = |src: &str, id: &str| rules(&er(src)).iter().any(|r| r.split(' ').next() == Some(id));
    assert!(has(&WORKS.replace(r"\relationship{uses}", r"\relationship[associative]{uses}"), "ER-35"));
    assert!(!has(&WORKS.replace(r"\relationship{uses}", r"\relationship[associative]{uses}"), "ER-6"));
    assert!(has(&format!("{WORKS}\\partof{{p}}(9,-3)\\link{{works}}{{p}}"), "ER-36"));
    assert!(has(
        &format!("{WORKS}\\entity{{x}}(12,0){{X}}\\isa{{g}}(12,-2){{x}}{{cd}}\\link{{works}}{{g}}"),
        "ER-36"
    ));
    assert!(has(&WORKS.replace("[associative]", "[associative, weak]"), "ER-37"));
    assert!(has(&WORKS.replace("[associative]", "[associative, dependency=E]"), "ER-37"));
    assert!(has(
        &format!("{WORKS}\\relationship[dependency=Id]{{has}}(9,-3){{has}}\\link{{works}}{{has}}"),
        "ER-38"
    ));
    assert!(has(&WORKS.replace(r"\link{works}{proj}{n}", ""), "ER-39"));
    assert!(has(&WORKS.replace(r"\link{works}{uses}{n}", ""), "ER-40"));
    assert!(!has(WORKS, "ER-40"));
    // a supertype that is associative: not an entity type
    assert!(has(&format!("{WORKS}\\isa{{g}}(12,-2){{works}}{{cd}}"), "ER-30"));
}

#[test]
fn a_weak_entity_type_identified_by_two_owners_needs_no_key_of_its_own() {
    let src = r"\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship[dependency=Id]{in}(2,-1.6){works in}
\relationship[dependency=Id]{on}(6,-1.6){on}
\entity[weak]{asg}(4,-3.2){Assignment}
\attributes[anchor=east]{asg}{Hours}
\link{emp}{in}{1}\link[double]{in}{asg}{n}
\link{proj}{on}{1}\link[double]{on}{asg}{n}
";
    assert!(!rules(&er(src)).iter().any(|r| r.starts_with("ER-1 ")), "{:?}", rules(&er(src)));
    // with one owner it does
    let one = src.replace(r"\link{proj}{on}{1}\link[double]{on}{asg}{n}", "");
    assert!(rules(&er(&one)).iter().any(|r| r.starts_with("ER-1 ")), "{:?}", rules(&er(&one)));
}

fn relations(src: &str) -> String {
    let doc = er(src);
    let s = transform(&doc, &Settings::default(), &Overrides::new());
    let issues: Vec<String> = s.issues.iter().map(|i| i.message.clone()).collect();
    format!("{}\n{}", to_text(&s, Marks::Tags, false, ""), issues.join("\n"))
}

fn has_line(text: &str, line: &str) {
    assert!(text.lines().any(|l| l.trim() == line), "no line {line:?} in\n{text}");
}

#[test]
fn it_gets_a_relation_of_its_own_that_the_others_refer_to() {
    let t = relations(WORKS);
    has_line(&t, "Employee_worksOn_Project : {(EmpNo (PK, FK), ProjNo (PK, FK), Hours)}");
    has_line(
        &t,
        "Employee_worksOn_Project_uses_Machine : {(EmpNo (PK, FK), ProjNo (PK, FK), SerialNo (PK, FK))}",
    );
    has_line(
        &t,
        "Employee_worksOn_Project_uses_Machine.(EmpNo, ProjNo) -> Employee_worksOn_Project.(EmpNo, ProjNo)",
    );
}

#[test]
fn also_when_single_complex_with_its_key_as_rm_table_gives_it() {
    let t = relations(&WORKS.replace(r"\link{emp}{works}{n}", r"\link{emp}{works}{1}"));
    has_line(&t, "Employee_worksOn_Project : {(EmpNo (FK), ProjNo (PK, FK), Hours)}");
    has_line(&t, "Employee_worksOn_Project_uses_Machine.ProjNo -> Employee_worksOn_Project.ProjNo");
}

#[test]
fn a_single_side_puts_the_foreign_key_into_its_relation() {
    let t = relations(&WORKS.replace(r"\link{uses}{mach}{n}", r"\link{uses}{mach}{1}"));
    has_line(&t, "Employee_worksOn_Project : {(EmpNo (PK, FK), ProjNo (PK, FK), Hours, SerialNo (FK))}");
}

#[test]
fn its_key_attributes_join_the_key_and_rm_choices_are_ignored() {
    let t = relations(
        &WORKS.replace("[associative]", "[associative, rm=proj]").replace("{Hours}", "{*Date, Hours}"),
    );
    has_line(&t, "Employee_worksOn_Project : {(EmpNo (PK, FK), ProjNo (PK, FK), Date (PK), Hours)}");
    has_line(
        &t,
        "Employee_worksOn_Project_uses_Machine.(EmpNo, ProjNo, Date) -> Employee_worksOn_Project.(EmpNo, ProjNo, Date)",
    );
    has_line(
        &t,
        "'works on' is an associative entity type, so it always gets a relation of its own; rm=proj is ignored",
    );
}

#[test]
fn the_weak_form_gives_the_same_relations() {
    let weak = r"\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no, Name}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no, Title}
\relationship[dependency=Id]{in}(2,-1.6){works in}
\relationship[dependency=Id]{on}(6,-1.6){on}
\entity[weak]{asg}(4,-3.2){Assignment}
\attributes[anchor=east]{asg}{Hours}
\link{emp}{in}{1}\link[double]{in}{asg}{n}
\link{proj}{on}{1}\link[double]{on}{asg}{n}
\relationship{uses}(4,-5.2){uses}
\entity{mach}(4,-7.2){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{asg}{uses}{n}
\link{uses}{mach}{n}
";
    let t = relations(weak);
    has_line(&t, "Assignment : {(EmpNo (PK, FK), ProjNo (PK, FK), Hours)}");
    has_line(&t, "Assignment_uses_Machine : {(EmpNo (PK, FK), ProjNo (PK, FK), SerialNo (PK, FK))}");
    has_line(&t, "Assignment_uses_Machine.(EmpNo, ProjNo) -> Assignment.(EmpNo, ProjNo)");
}

/// The relations' columns and foreign keys, without the relations' names.
fn shape_of(src: &str) -> Vec<String> {
    let t = relations(src);
    let mut out: Vec<String> =
        t.lines().filter_map(|l| l.split_once(" : ").map(|(_, cols)| cols.to_string())).collect();
    out.sort();
    out
}

#[test]
fn it_can_become_a_relationship_type_again_only_while_nothing_takes_part_in_it() {
    let doc = er(WORKS);
    let why = leave_refusal(&doc, "works").expect("refused");
    assert!(why.contains("'uses' takes part in 'works on'"), "{why}");
    assert_eq!(leave_refusal(&er(&WORKS.replace(r"\link{works}{uses}{n}", "")), "works"), None);
}

#[test]
fn the_weak_form_and_back() {
    let mut doc = er(WORKS);
    assert_eq!(weak_form_refusal(&doc, "works"), None);
    to_weak_form(&mut doc, "works").unwrap();
    let weak = doc.to_text();
    assert!(weak.contains(r"\entity[weak]{works}(4,0){works on}"), "{weak}");
    assert!(
        weak.contains(r"\link{emp}{works-emp}{1}") && weak.contains(r"\link[double]{works-emp}{works}{n}"),
        "{weak}"
    );
    assert!(rules(&doc).is_empty(), "{:?}\n{weak}", rules(&doc));
    assert_eq!(shape_of(&weak), shape_of(WORKS), "{weak}");
    assert_eq!(associative_refusal(&doc, "works"), None);
    from_weak_form(&mut doc, "works").unwrap();
    let back = doc.to_text();
    assert!(back.contains(r"\relationship[associative]{works}(4,0){works on}"), "{back}");
    assert!(rules(&doc).is_empty(), "{:?}\n{back}", rules(&doc));
    assert_eq!(shape_of(&back), shape_of(WORKS), "{back}");
    assert!(!back.contains("works-emp"), "{back}");
}

#[test]
fn single_complex_and_min_max_say_the_same_in_both_forms() {
    for src in [
        WORKS.replace(r"\link{emp}{works}{n}", r"\link{emp}{works}{1}"),
        format!(
            "\\setup{{card notation=minmax}}\n{}",
            WORKS
                .replace(r"\link{emp}{works}{n}", r"\link{emp}{works}{(0,*)}")
                .replace(r"\link{works}{proj}{n}", r"\link{works}{proj}{(1,*)}")
                .replace(r"\link{works}{uses}{n}", r"\link{works}{uses}{(0,*)}")
                .replace(r"\link{uses}{mach}{n}", r"\link{uses}{mach}{(0,*)}")
        ),
    ] {
        let mut doc = er(&src);
        to_weak_form(&mut doc, "works").unwrap();
        assert!(rules(&doc).is_empty(), "{:?}", rules(&doc));
        if !src.contains("{works}{1}") {
            assert_eq!(shape_of(&doc.to_text()), shape_of(&src), "{}", doc.to_text());
        } else {
            // with a single side the weak form keys on both owners' keys (a superkey), the
            // associative entity type on the one that identifies it
            let weak = relations(&doc.to_text());
            has_line(&weak, "worksOn : {(EmpNo (PK, FK), ProjNo (PK, FK), Hours)}");
        }
        from_weak_form(&mut doc, "works").unwrap();
        assert_eq!(shape_of(&doc.to_text()), shape_of(&src), "{}", doc.to_text());
        // the same lines and cardinalities as before (in either direction)
        let back = doc.to_text();
        for l in src.lines().filter(|l| l.starts_with(r"\link")) {
            let parts: Vec<&str> =
                l.trim_start_matches(r"\link{").trim_end_matches('}').split("}{").collect();
            let [a, b, card] = parts.as_slice() else { panic!("{l}") };
            let reversed = format!("\\link{{{b}}}{{{a}}}{{{card}}}");
            assert!(back.contains(l) || back.contains(&reversed), "{l} missing in\n{back}");
        }
    }
}

#[test]
fn what_cannot_be_converted() {
    let doc = er(WORKS);
    assert!(weak_form_refusal(&doc, "uses").is_some());
    assert!(associative_refusal(&doc, "emp").is_some(), "not weak");
    let one = er(&WORKS.replace(r"\link{works}{proj}{n}", ""));
    assert!(weak_form_refusal(&one, "works").is_some(), "one participant");
    let e_dep = r"\entity{a}(0,0){A}
\attributes{a}{*Id}
\relationship[dependency=E]{d}(4,0){has}
\entity[weak]{w}(8,0){W}
\attributes{w}{*No}
\link{a}{d}{1}\link[double]{d}{w}{n}";
    assert!(associative_refusal(&er(e_dep), "w").is_some(), "an E dependency");
}
