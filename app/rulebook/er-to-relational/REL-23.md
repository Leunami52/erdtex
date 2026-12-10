+++
id = "REL-23"
title = "An associative entity type gets a relation of its own"
kind = "conversion"
applies = ["associative entity type", "relation"]
see = ["ER-41", "ER-42", "REL-11", "REL-13", "REL-14", "REL-20"]
+++
**Rule.** An associative entity type **becomes** a relation of its own, whatever its cardinalities; the
relationship types that take part in it refer to its primary key, as to an entity type's.

**Conditions.**

- Its primary key is the one its relationship type would get as a relation of its own (`rm=table`): for
  many-to-many all its participants' keys, for one-to-many the key of the side that identifies it, for
  more than two participants as for any such relationship type (REL-13, REL-14). Its own key attributes
  join it, as for any relationship type (REL-11).
- A relationship type that takes part in it is converted as usual, with the associative entity type as
  one of its sides: its foreign key to it consists of all the columns of that primary key. Where the
  rules put a foreign key into the associative entity type's relation (a single side), it goes there.
- The choices `rm=fold` and `rm=` *an entity type* don't apply to it; a diagram that asks for one gets a
  warning, and its own relation.
- With the default naming, a relation that refers to it is named after its relation
  (*Employee_worksOn_Project_uses_Machine*).

**Why.** Other relations refer to it, so its rows need a key of their own; folded into one participant's
relation, it would have none to refer to.

**Examples.**

```erd converts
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

```relations result
Employee_worksOn_Project : {(_/EmpNo/_, _/ProjNo/_, Hours)}
Employee_worksOn_Project_uses_Machine : {(_/EmpNo/_, _/ProjNo/_, _/SerialNo/_)}
```

Each work on a project uses one machine: the foreign key goes into the associative entity type's
relation.

```erd converts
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
\link{uses}{mach}{1}
```

```relations result
Employee_worksOn_Project : {(_/EmpNo/_, _/ProjNo/_, Hours, /SerialNo/)}
```
