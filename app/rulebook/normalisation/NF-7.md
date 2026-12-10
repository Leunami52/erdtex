+++
id = "NF-7"
title = "An FD that can't be put on one relation"
kind = "hint"
applies = ["functional dependency", "relation"]
see = ["NF-1", "ER-46"]
+++
**Rule.** The names of an FD **should** end up in one relation (a hint).

**What the program does.** A hint, *"the FD … isn't checked: … isn't a column of …, which holds the
rest"*, at its element; the FD is left out of the normal forms.

**Why.** An FD is about the rows of one relation. Some names the diagram allows may not be columns of
the relation where the rest go: a relationship type with no participants has no relation at all, and
the transformation's choices decide where some columns go.

**Examples.**

```erd violates NF-7
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo}
\relationship{r}(4,0){rates}
\attributes[anchor=north]{r}{Score, Note}
\link{e}{r}{n}
\fd{r}{Score -> Note}
```
