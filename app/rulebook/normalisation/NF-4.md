+++
id = "NF-4"
title = "Second normal form"
kind = "hint"
fix = "Normalise…"
applies = ["relation", "relationship type", "functional dependency"]
see = ["NF-2", "NF-5"]
+++
**Rule.** A relation **should** be in *second normal form* (2NF): no column outside the candidate keys
depends on a part of a key alone (a hint).

**What the program does.** A hint, *"… is in 1NF, not 2NF: EmpNo -> EmpName (EmpNo is only a part of a
key, yet it determines EmpName)"*, at the element of the FD that says it, with the fix *Normalise…*. The *Normal forms* tab shows
the relation with its keys and FDs.

**Why.** A relationship type's relation is keyed by its participants' keys together. An attribute that
depends on one participant alone, such as an employee's name in *works on*, is stored once per project
the employee works on, and must be changed in all of them. It belongs to that entity type.

**Examples.**

```erd violates NF-4
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo}
\entity{p}(8,0){Project}
\attributes[anchor=north]{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{n}
\attributes[anchor=north]{w}{Hours, EmpName}
\fd{w}{EmpNo -> EmpName}
```

```erd follows
\entity{e}(0,0){Employee}
\attributes[anchor=north]{e}{*EmpNo, EmpName}
\entity{p}(8,0){Project}
\attributes[anchor=north]{p}{*ProjNo}
\relationship{w}(4,0){works on}
\link{e}{w}{n}
\link{w}{p}{n}
\attributes[anchor=north]{w}{Hours}
```
