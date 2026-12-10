+++
id = "NF-2"
title = "Candidate keys and a minimal cover"
kind = "meaning"
applies = ["relation", "functional dependency"]
see = ["NF-1", "NF-4"]
+++
**Rule.** A *candidate key* is a set of columns that determines all of them and has no smaller part
that does; a *minimal cover* is a smallest set of FDs that says the same as all of them.

**Why.** The normal forms are defined with the candidate keys: a column in some candidate key is
*prime*. A minimal cover shows the FDs that matter, without those that follow from others.

**How the program finds them.** Every key holds the columns that no FD determines; the other columns
that appear on some left side are added, smallest sets first, and a set is kept if it determines
everything and holds no key found before. For a cover, each FD is split to one column on the right,
columns that aren't needed on the left are dropped, and FDs that follow from the rest are removed; FDs
with the same left side are shown together.

| FDs | Candidate keys | Minimal cover |
|---|---|---|
| `Street, City -> Zip`, `Zip -> City` | (Street, City), (Street, Zip) | the same two |
| `A -> B, C`, `B -> C`, `A, B -> C` | (A) | `A -> B`, `B -> C` |

The *Normal forms* tab shows both for each relation with written FDs.
