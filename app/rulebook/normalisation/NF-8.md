+++
id = "NF-8"
title = "What the analysis doesn't cover"
kind = "meaning"
applies = ["relation"]
see = ["NF-6"]
+++
**Rule.** The program checks the normal forms up to BCNF, with functional dependencies only.

**Why.** Fourth and fifth normal form need multi-valued and join dependencies (a set of values that
depends on a key independently of another set; a relation that is the join of its projections), which
the diagrams don't describe. Most of what they are about is drawn in ER anyway: a multi-valued
attribute gets a relation of its own, and a ternary relationship type that is really two binary ones
should be drawn as two.

- The analysis follows the schema the Relational Schema window builds, with its decisions: a choice
  there can move columns into another relation, and with them FDs.
- FDs on columns that are NULL in some rows are treated as if every row had a value.
- A key search over very many columns stops at a limit; the tab then says so.
- *Normalise…* cures three cases in the diagram (NF-9 to NF-11); for the others it explains and shows
  the relation split in two.
