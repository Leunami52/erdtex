+++
id = "REL-24"
title = "NOT NULL, default value and check"
kind = "conversion"
applies = ["attribute", "attribute list", "Chen attribute", "relation"]
see = ["REL-25", "ER-43", "ER-44", "REL-4"]
+++
**Rule.** An attribute marked `!` **becomes** a column that is NOT NULL; a default value **becomes** the
column's `DEFAULT`, a check a `CHECK` constraint of its relation.

**Conditions.**

- In a list: `!Name`, and a group at the end of the item, after a space:
  `Price : numeric(8,2) [default=0, check={Price >= 0}]`. A Chen attribute takes the same as options:
  `required`, `default=…`, `check=…`. None of it is drawn.
- `!` on a composite attribute makes all its parts NOT NULL; on a part, that part. A key is NOT NULL
  anyway.
- The default value is SQL, written as given (`0`, `'new'`, `CURRENT_DATE`).
- The check is SQL; its names that are columns of the relation (case ignored) are written as the script
  writes those columns, as in a formula (REL-4).
- Where a relation holds rows of several types (a generalisation stored in one relation, REL-17), its
  columns can't be NOT NULL: the schema's notes say which mark is lost.
- Derived attributes take none of it (ER-43); multi-valued ones only the check (ER-44).

**Why.** Whether a value may be missing, what it starts as and what it must satisfy are part of what the
data means; a schema that knows them refuses wrong data instead of storing it.

**Examples.**

```erd converts
\entity{product}(0,0){Product}
\attributes{product}{*Product no, !Name, Price : numeric(8,2) [default=0, check={Price >= 0}]}
```

```relations result
Product : {(_ProductNo_, Name, Price)}
```
