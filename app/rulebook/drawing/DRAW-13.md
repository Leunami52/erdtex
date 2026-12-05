+++
id = "DRAW-13"
title = "Associative entity types aren't linked to IS_A, CAN_BE or PART_OF"
kind = "refused"
applies = ["associative entity type", "IS_A", "CAN_BE", "PART_OF", "line"]
see = ["ER-41", "ER-36"]
+++
**Rule.** A line **must not** join an associative entity type and an IS_A, a CAN_BE or a PART_OF.

**What the program does.** Refused: *"associative entity types cannot take part in IS_A, CAN_BE or PART_OF"*.

**Why.** See ER-36.

**Examples.**

```erd refused DRAW-13
\entity{car}(0,0){Car}
\attributes[anchor=north]{car}{*Car no}
\entity{drv}(8,0){Driver}
\attributes[anchor=north]{drv}{*Licence no}
\relationship[associative]{rent}(4,0){rents}
\link{car}{rent}{n}
\link{rent}{drv}{n}
\partof{p}(4,-2.4)
\entity{w}(4,-4.6){Wheel}
\attributes[anchor=west]{w}{*Wheel no}
\link{p}{w}{n}
\link{rent}{p}{1}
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
