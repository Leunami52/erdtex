+++
book = "Normalisation"
prefix = "NF"
order = 6
+++
Functional dependencies and the normal forms of the relational schema: what the *Normal forms* tab of
the Relational Schema window shows, and the hints in the Problems panel.

A functional dependency (FD) is written on an entity type or a relationship type
(`\fd{employee}{Zip -> City}`, or in its *Element* pane). The program puts each FD on the relation that
holds its attributes, adds the FDs that follow from the relation's keys, and works out the relation's
normal form. Diagrams without FDs get none of this: each relation is then in BCNF by its keys alone.
The hints here are **should**s: a relation that isn't in the next normal form stores something more than
once.
