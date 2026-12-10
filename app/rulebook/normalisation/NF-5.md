+++
id = "NF-5"
title = "Third normal form"
kind = "hint"
fix = "Normalise…"
applies = ["relation", "entity type", "functional dependency"]
see = ["NF-4", "NF-6"]
+++
**Rule.** A relation **should** be in *third normal form* (3NF): for every FD `X -> A`, X is a superkey
or A is part of a candidate key (a hint).

**What the program does.** A hint, *"… is in 2NF, not 3NF: Zip -> City (City depends on the key only
through Zip, which isn't a key)"*, at the element of the FD, with the fix *Normalise…*.

**Why.** The city of each employee is stored again and again for the same zip code: change one and the
others disagree. The zip code and its city are an entity type of their own, with a relationship to the
employees.

**Examples.**

```erd violates NF-5
\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}
```

```erd follows
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo, Name}
\relationship{l}(4,0){lives in}
\entity{t}(8,0){Town}
\attributes[anchor=north]{t}{*Zip, City}
\link{e}{l}{n}
\link{l}{t}{1}
```
