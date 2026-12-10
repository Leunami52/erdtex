+++
id = "GSM-13"
title = "An FD belongs to an object type and names its attributes"
kind = "warning"
applies = ["functional dependency", "abstract type", "subtype"]
fix = "Remove '…' from the FD, or remove the FD"
see = ["GSM-1"]
+++
**Rule.** A functional dependency **should** belong to an abstract type or a subtype, have names on both
sides of `->`, and name only its single-valued attributes, by the label of the attribute line or the
type it leads to.

**What the program does.** An error where the FD belongs to something else or lacks a side, a warning
for a name that isn't an attribute (*"the FD … names '…', which isn't an attribute here"*) or one that is
multi-valued, a hint for a trivial FD; each with a fix that removes the name or the FD. GSM has no keys,
so there are no normal forms here: the conversion to ER carries the FDs over to the entity types, where
they are analysed.

**Why.** The same as in ER: an FD is about the values of one type's attributes, so each name must be one
of them.

**Examples.**

```gsmd violates GSM-13
\abstract{p}(0,0){Person}
\representable{z}(4,0){Zip}
\representable{c}(4,2){City}
\attribute{p}{z}{}
\attribute{p}{c}{}
\fd{p}{Postcode -> City}
```

```gsmd follows
\abstract{p}(0,0){Person}
\representable{z}(4,0){Zip}
\representable{c}(4,2){City}
\attribute{p}{z}{}
\attribute{p}{c}{}
\fd{p}{Zip -> City}
```
