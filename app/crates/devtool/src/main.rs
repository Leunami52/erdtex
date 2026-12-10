//! Developer commands, built with `cargo build -p devtool --release`:
//!
//!     devtool svg FILE OUT.svg                   the diagram drawn by the core (tools/compare_latex.py)
//!     devtool sql-variants DIALECT FILE...       the SQL of each ER file in every variant, as JSON
//!                                                (tools/check_sql.py runs them in real databases)
//!
//! The variants, for both naming styles of relations: the diagram as stored with both quotings and
//! both rule sets, every other valid option of every decision the relational schema asks, and for a
//! diagram with functional dependencies the schema by 3NF synthesis and by BCNF decomposition.

use std::process::ExitCode;

use diagram_core::document::{Document, Kind, kind_for, normalize_newlines};
use diagram_core::fonts::Metrics;
use diagram_core::layout::{FontEngine, Layout};
use diagram_core::normal::{Decompose, decompose_schema, report};
use diagram_core::relational::{Overrides, Quote, RelNaming, Settings, to_sql, transform};
use diagram_core::style::LabelLanguage;
use serde_json::{Value, json};

fn read(path: &str) -> Result<(String, Kind), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let text = normalize_newlines(&text);
    let ext = std::path::Path::new(path).extension().map(|e| format!(".{}", e.to_string_lossy()));
    let kind = kind_for(ext.as_deref(), &text);
    Ok((text, kind))
}

fn svg(args: &[String]) -> Result<(), String> {
    let (Some(input), Some(output)) = (args.first(), args.get(1)) else {
        return Err("usage: devtool svg FILE OUT.svg".into());
    };
    let metrics = Metrics::DesignSizes;
    let (text, kind) = read(input)?;
    let doc = Document::parse(&text, kind).map_err(|e| format!("{input}: {e}"))?;
    let engine = FontEngine { metrics };
    let lay =
        Layout::new(&doc, &engine, LabelLanguage::English).run().map_err(|e| format!("{input}: {e}"))?;
    for (k, gx) in lay.gfx.iter().enumerate() {
        for w in &gx.warnings {
            eprintln!("element {k}: {w}");
        }
    }
    let svg = diagram_core::svg::render(&lay, diagram_core::svg::TextMode::Outlines, metrics, 4.0);
    std::fs::write(output, svg).map_err(|e| format!("{output}: {e}"))
}

fn sql_variants(args: &[String]) -> Result<(), String> {
    let Some((dialect, files)) = args.split_first() else {
        return Err("usage: devtool sql-variants DIALECT FILE...".into());
    };
    let mut out = Vec::new();
    for path in files {
        let (text, kind) = read(path)?;
        if kind != Kind::Er {
            continue;
        }
        let Ok(doc) = Document::parse(&text, kind) else { continue };
        let name =
            std::path::Path::new(path).file_name().map_or(path.clone(), |n| n.to_string_lossy().into());
        for (naming, rel_naming) in
            [("entities", RelNaming::Entities), ("relationship", RelNaming::Relationship)]
        {
            let mut push =
                |what: String, settings: &Settings, ov: &Overrides, quote: Quote, quoting: &str| {
                    let schema = transform(&doc, settings, ov);
                    out.push(json!({
                        "name": format!("{name} {naming} {what} quote {quoting}"),
                        "sql": to_sql(&schema, dialect, quote, true, "", 255),
                    }));
                };
            let plain = Settings { rel_naming, ..Settings::default() };
            for rules in [None, Some("db1")] {
                let settings =
                    Settings { rel_naming, rules: rules.map(str::to_string), ..Settings::default() };
                for (quoting, quote) in [("needed", Quote::Needed), ("all", Quote::All)] {
                    push(
                        format!("as stored, rules {}", rules.unwrap_or("default")),
                        &settings,
                        &Overrides::new(),
                        quote,
                        quoting,
                    );
                }
            }
            // each other valid option of each decision on its own
            let base = transform(&doc, &plain, &Overrides::new());
            for d in &base.decisions {
                for (i, c) in d.options.iter().enumerate() {
                    if i == d.current || !c.valid {
                        continue;
                    }
                    let mut ov = Overrides::new();
                    ov.insert(d.element_id.clone(), c.assign.iter().cloned().collect());
                    push(format!("{} option {i}", d.element_id), &plain, &ov, Quote::Needed, "needed");
                }
            }
            // with functional dependencies: the schema decomposed (the Normal forms tab's Output)
            if !diagram_core::fd::check_all(&doc).is_empty() {
                let nf = report(&doc, &base);
                for (what, how) in [("3nf", Decompose::Synthesis3nf), ("bcnf", Decompose::Bcnf)] {
                    let (schema, _) = decompose_schema(&base, &nf, how);
                    for (quoting, quote) in [("needed", Quote::Needed), ("all", Quote::All)] {
                        out.push(json!({
                            "name": format!("{name} {naming} decomposed {what} quote {quoting}"),
                            "sql": to_sql(&schema, dialect, quote, true, "", 255),
                        }));
                    }
                }
            }
        }
    }
    println!("{}", Value::Array(out));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("svg") => svg(&args[1..]),
        Some("sql-variants") => sql_variants(&args[1..]),
        _ => Err("usage: devtool svg FILE OUT.svg | devtool sql-variants DIALECT FILE...".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
