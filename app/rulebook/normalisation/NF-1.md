+++
id = "NF-1"
title = "A functional dependency"
kind = "meaning"
applies = ["functional dependency", "entity type", "relationship type", "relation"]
see = ["NF-2", "ER-46"]
+++
**Rule.** `X -> Y` means: two rows that agree on the columns X agree on the columns Y.

**Why.** Keys say which rows are different entities; FDs say more about the data, such as that a zip
code fixes the city. They are facts of the domain, not of a particular table: written once in the
diagram, they hold in every relation that holds their columns.

**Written and implied.** The program takes the FDs written in the diagram and adds those that follow
from each relation's keys: the primary key, each unique attribute (`+`), each unique group and each
further key a relationship type's cardinalities give determine all the other columns. Those implied FDs
are shown greyed and never written into the file.

**Closure.** The columns a set X determines, directly or through a chain (`A -> B` and `B -> C` give
`A -> C`), are the *closure* of X. X is a *superkey* if its closure holds every column.

| Written | The relation | What follows |
|---|---|---|
| `Zip -> City` on Employee | Employee(<u>EmpNo</u>, Name, Zip, City) | EmpNo determines everything (key), Zip determines City |
| `EmpNo, ProjNo -> Hours` on *works on* | WorksOn(<u>EmpNo, ProjNo</u>, Hours) | nothing new: it follows from the key |

**Examples.**

```erd shows
\entity{e}(0,0){Employee}
\attributes{e}{*EmpNo, Name, Zip, City}
\fd{e}{Zip -> City}
```
