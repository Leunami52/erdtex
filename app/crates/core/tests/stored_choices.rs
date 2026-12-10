//! Conversion choices kept in the files: which decisions come from stored options, and which stored
//! options no longer apply (ER -> relational); GSM -> ER answers stored, read back and checked.

use diagram_core::document::{Document, Kind};
use diagram_core::relational::{Overrides, Settings, transform};

fn er(src: &str) -> Document {
    Document::parse(src, Kind::Er).unwrap()
}

const BASE: &str = r"\entity{a}(0,0){A}
\attributes{a}{*A no}
\entity{b}(8,0){B}
\attributes{b}{*B no}
";

/// (decisions marked stored, outdated options as `id key=value`)
fn stored_and_outdated(src: &str) -> (Vec<String>, Vec<String>) {
    let s = transform(&er(src), &Settings::default(), &Overrides::new());
    (
        s.decisions.iter().filter(|d| d.stored).map(|d| d.element_id.clone()).collect(),
        s.outdated.iter().map(|o| format!("{} {}={}", o.element_id, o.key, o.value)).collect(),
    )
}

#[test]
fn choices_that_apply_are_marked_stored() {
    let one_n = format!(
        "{BASE}\\relationship[rm=table]{{r}}(4,0){{r}}\n\\link{{a}}{{r}}{{1}}\\link{{r}}{{b}}{{n}}\n"
    );
    assert_eq!(stored_and_outdated(&one_n), (vec!["r".to_string()], vec![]));
    // the default written out (as older versions or a hand may do) counts as stored, not outdated
    let one_one =
        format!("{BASE}\\relationship[rm=a]{{r}}(4,0){{r}}\n\\link{{a}}{{r}}{{1}}\\link{{r}}{{b}}{{1}}\n");
    assert_eq!(stored_and_outdated(&one_one), (vec!["r".to_string()], vec![]));
    let isa = format!(
        "{BASE}\\isa[rm=1, rm category=relation]{{g}}(0,-2){{a}}{{cd}}\n\\entity{{s}}(0,-4){{S}}\\link{{s}}{{g}}\n"
    );
    assert_eq!(stored_and_outdated(&isa), (vec!["g".to_string()], vec![]));
    let plain = format!("{BASE}\\relationship{{r}}(4,0){{r}}\n\\link{{a}}{{r}}{{1}}\\link{{r}}{{b}}{{n}}\n");
    assert_eq!(stored_and_outdated(&plain), (vec![], vec![]));
}

#[test]
fn choices_that_no_longer_apply_are_listed() {
    // fold is for relationships of more than two; fk for recursive ones; the entity isn't a side
    for (opts, want) in [("rm=fold", "r rm=fold"), ("rm=fk", "r rm=fk"), ("rm=x", "r rm=x")] {
        let src = format!(
            "{BASE}\\relationship[{opts}]{{r}}(4,0){{r}}\n\\link{{a}}{{r}}{{1}}\\link{{r}}{{b}}{{n}}\n"
        );
        assert_eq!(stored_and_outdated(&src).1, vec![want.to_string()], "{opts}");
    }
    // nothing is decided about an entity type; a generalisation's category without rm=1
    let entity = r"\entity[rm=table]{a}(0,0){A}\attributes{a}{*No}";
    assert_eq!(stored_and_outdated(entity).1, vec!["a rm=table".to_string()]);
    let isa = format!(
        "{BASE}\\isa[rm=3, rm category=relation]{{g}}(0,-2){{a}}{{cd}}\n\\entity{{s}}(0,-4){{S}}\\link{{s}}{{g}}\n"
    );
    assert_eq!(
        stored_and_outdated(&isa),
        (vec!["g".to_string()], vec!["g rm category=relation".to_string()])
    );
    let s = transform(&er(entity), &Settings::default(), &Overrides::new());
    assert_eq!(s.outdated[0].reason, "nothing is decided about 'A' any more");
}

fn festival_gsm() -> Document {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/festival.gsmd");
    Document::parse(&std::fs::read_to_string(p).unwrap(), Kind::Gsm).unwrap()
}

#[test]
fn gsm_to_er_answers_are_stored_and_read_back() {
    use diagram_core::gsm2er::{AttrNames, ConversionSettings, convert, store_answers, stored_settings};
    let mut gsm = festival_gsm();
    let first = convert(&gsm, &ConversionSettings::default(), None).unwrap();
    assert!(first.choices.len() >= 3);
    assert!(
        first.choices.iter().all(|c| !c.anchors.is_empty() && !c.stored),
        "every question has its elements"
    );
    // change one answer in the dialog, then store them all
    let changed = first.choices.first().unwrap();
    let other = changed.options.iter().find(|o| o.0 != changed.current).unwrap().0.clone();
    let settings = ConversionSettings {
        attr_names: AttrNames::Type,
        add_keys: false,
        choices: [(changed.key.clone(), other.clone())].into(),
    };
    let c = convert(&gsm, &settings, None).unwrap();
    store_answers(&mut gsm, &c, &settings);
    let text = gsm.to_text();
    assert_eq!(
        text.matches("er=").count(),
        c.choices.iter().map(|c| c.anchors.len()).sum::<usize>(),
        "{text}"
    );
    assert!(text.contains("er attr names=type") && text.contains("er keys=false"), "{text}");
    assert_eq!(stored_settings(&gsm), (Some(AttrNames::Type), Some(false)));
    // the next conversion starts with them, marked stored
    let gsm = Document::parse(&text, Kind::Gsm).unwrap();
    let again = convert(&gsm, &ConversionSettings::default(), None).unwrap();
    let same = again.choices.iter().find(|c| c.key == changed.key).unwrap();
    assert_eq!(same.current, other);
    assert!(again.choices.iter().all(|c| c.stored), "all stored");
    assert!(again.outdated.is_empty(), "{:?}", again.outdated);
    // the dialog's answer still wins, and isn't marked stored
    let over = ConversionSettings {
        choices: [(changed.key.clone(), changed.current.clone())].into(),
        ..Default::default()
    };
    let c = convert(&gsm, &over, None).unwrap();
    let c0 = c.choices.iter().find(|c| c.key == changed.key).unwrap();
    assert!(c0.current == changed.current && !c0.stored);
}

#[test]
fn gsm_to_er_answers_that_no_longer_apply_are_listed() {
    use diagram_core::gsm2er::{ConversionSettings, convert};
    // an answer on an element the conversion asks nothing about, and one that isn't an answer
    let gsm = Document::parse(
        r"\abstract[er=entity]{person}(0,0){Person}
\representable{name}(4,0){Name}
\attribute{person}{name}{has}
\representable{phone}(0,-3){Phone}
\multiattribute[er=sometimes]{person}{phone}{has}
",
        Kind::Gsm,
    )
    .unwrap();
    let c = convert(&gsm, &ConversionSettings::default(), None).unwrap();
    let reasons: Vec<&str> = c.outdated.iter().map(|o| o.reason.as_str()).collect();
    assert_eq!(c.outdated.len(), 2, "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("asks nothing about this element")), "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("'sometimes' isn't an answer")), "{reasons:?}");
    // the question takes its default meanwhile
    let multi = c.choices.iter().find(|c| c.rule == "G2E-5").unwrap();
    assert_eq!((multi.current.as_str(), multi.stored), ("entity", false));
}
