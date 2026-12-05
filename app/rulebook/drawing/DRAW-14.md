+++
id = "DRAW-14"
title = "Associative entity types aren't linked to weak relationship types"
kind = "refused"
applies = ["associative entity type", "weak relationship type", "line"]
see = ["ER-41", "ER-38"]
+++
**Rule.** A line **must not** join an associative entity type and a weak relationship type (with E or Id).

**What the program does.** Refused: *"associative entity types cannot take part in weak relationships"*.

**Why.** See ER-38.

**Examples.**

```erd refused DRAW-14
\entity{emp}(0,0){Employee}
\attributes[anchor=north]{emp}{*Emp no}
\entity{proj}(8,0){Project}
\attributes[anchor=north]{proj}{*Proj no}
\relationship[associative]{works}(4,0){works on}
\link{emp}{works}{n}
\link{works}{proj}{n}
\relationship[dependency=Id]{has}(4,-2.4){has}
\entity[weak]{rep}(4,-4.6){Report}
\attributes[anchor=west]{rep}{*Report no}
\link[double]{has}{rep}{n}
\link{works}{has}{1}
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
