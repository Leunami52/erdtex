+++
id = "DRAW-12"
title = "Associative entity types aren't linked to one another"
kind = "refused"
applies = ["associative entity type", "line"]
see = ["ER-41", "ER-35"]
+++
**Rule.** A line **must not** join two associative entity types.

**What the program does.** Refused: *"associative entity types cannot be linked to each other"*.

**Why.** One can't take part in the other (ER-35).

**Examples.**

```erd refused DRAW-12
\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship[associative]{works}(4,0){works on}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship[associative]{uses}(4,-2.4){uses}
\entity{mach}(4,-4.6){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{uses}{mach}{n}
\link{works}{uses}{n}
```

```erd allowed
\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship[associative]{works}(4,0){works on}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship{uses}(4,-2.4){uses}
\entity{mach}(4,-4.6){Machine}
\attributes[anchor=west]{mach}{*Serial no}
\link{uses}{mach}{n}
\link{works}{uses}{n}
```
