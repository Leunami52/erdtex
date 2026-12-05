+++
id = "ER-6"
title = "Relationship types are not linked to one another"
kind = "error"
applies = ["relationship type", "PART_OF", "associative entity type", "line"]
fix = "Make … an associative entity type"
see = ["ER-41", "ER-42", "DRAW-4", "ER-5", "ER-7", "ER-35"]
+++
**Rule.** A line **must not** join two relationship types: a relationship type connects entity types,
not other relationships. An associative entity type is the exception: a relationship type may take part
in it (ER-41).

**What the program does.** An error, *"two relationships are linked directly; to relate one to the
other, make it an associative entity type"*, at the line, with the fix *Make … an associative entity
type*. The fix chooses the one with more participants (the line's first end on a tie), never a weak one.

- PART_OF counts as a relationship type here, and weak relationship types (with E or Id) as well.
- While drawing, such a line is refused (DRAW-4); the error finds it in a file written by hand.
- A line between two associative entity types is ER-35; between one and PART_OF, ER-36.
- A line between a relationship type and a generalisation (IS_A, CAN_BE) is a different error: ER-7.

**Why.** A relationship relates entities. To relate a relationship to something else, the relationship
first has to become something that can take part: an associative entity type, or a weak entity type
identified by its participants (ER-42). A ternary relationship type of all three looks shorter, but it
means something else.

**Examples.**

```erd violates ER-6
\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship{works}(4,0){works on}
\attributes[anchor=north east]{works}{Hours}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship{uses}(4,-2.4){uses}
\entity{mach}(4,-4.6){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{works}{uses}{n}
\link{uses}{mach}{n}
```

```erd follows
\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship[associative]{works}(4,0){works on}
\attributes[anchor=north east]{works}{Hours}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship{uses}(4,-2.4){uses}
\entity{mach}(4,-4.6){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{works}{uses}{n}
\link{uses}{mach}{n}
```
