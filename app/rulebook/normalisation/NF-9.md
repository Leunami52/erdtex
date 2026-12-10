+++
id = "NF-9"
title = "Normalise…: an entity type of its own"
kind = "conversion"
applies = ["entity type", "functional dependency"]
see = ["NF-5", "NF-10", "NF-11", "NF-12"]
+++
**Rule.** An FD `X -> Y` of an entity type, with X no key, **becomes** an entity type of its own with
key X and the attributes Y, linked to the old one by a new relationship type.

*Normalise…* is the fix of the hints NF-4, NF-5 and NF-6, and a button in the *Normal forms* tab. It
opens a preview first: what it will do and why, the names of the new elements, the relations now and
afterwards, and the diagram afterwards. **Apply** is one step that **Undo** takes back. Which cure it
offers depends on the FD:

| The FD | The cure |
|---|---|
| of an entity type, `X -> Y`, X no key | this page |
| of a relationship type, a participant's key determines its attributes | NF-10 |
| of a binary relationship type, between its participants' keys | NF-11 |
| any other | none: the preview explains why and shows the relation split in two (NF-12) |

**Conditions.** X and Y are attributes of the entity type itself (not inherited, not an owner's key,
not parts of a composite attribute), and Y holds no key or unique attribute (that case, 3NF but not
BCNF, would identify the entity type differently). Y also takes what other FDs with the same X
determine.

**What changes.**

- The new entity type is named after X (`Zip`) and the relationship type `has`; the preview asks for
  both names. The entity type's name must be free.
- X becomes its key, and both move there, list items or Chen attributes alike.
- Each old entity has one new partner: exactly one if X is NOT NULL (`!Zip`), else at most one; each new
  one has one or more old ones. The labels follow the diagram's notation (`n` and `1` or `c`; `(1,1)` or
  `(0,1)` and `(1,*)` in min-max).
- The FD goes, as the new key says it, and so do others with left side X. FDs among the moved
  attributes move along. The new elements go where they overlap nothing, if there is such a place.

**Why.** Each zip code's city is then stored once, in its own relation. The relationship type is
stored with Employee as a foreign key Zip, so the relations hold the same data, without repeating it.

**Examples.**

```erd converts
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}
```

```erd result
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo, Name}
\entity{zip}(8,0){Zip}
\relationship{has}(4,0){has}
\link{e}{has}{n}
\link{has}{zip}{c}
\attributes{zip}{*Zip, City}
```
