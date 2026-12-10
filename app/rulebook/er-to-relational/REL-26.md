+++
id = "REL-26"
title = "A stored choice that no longer applies"
kind = "hint"
applies = ["relationship type", "IS_A", "CAN_BE", "entity type", "associative entity type"]
fix = "Remove …"
see = ["REL-8", "REL-12", "REL-13", "REL-17"]
+++
**Rule.** A choice of the relational schema stored on an element (`rm=…`, `rm key=…`, `rm category=…`)
**should** be one that a decision about the element still offers.

**What the program does.** A hint, *"the stored choice … no longer applies: …"*, at the element, with the
fix *Remove …*. The Relational Schema window lists such choices above its decisions, each with *Remove*,
and marks every decision whose choice is stored in the diagram (*stored in the diagram*). A choice that
no longer applies is ignored: the decision takes its default.

- *Nothing is decided about it any more*: the element asks no question now, such as a relationship
  type that got key attributes (always a relation of its own) or became associative.
- *Isn't one of the choices now*: the element still asks, but not this, such as `rm=fold` on a
  relationship type that has only two sides left, `rm=fk` on one that is no longer recursive, or
  `rm=<entity>` naming an entity type that is no longer a side.
- `rm name=…` names a relation and isn't a choice: it never gets this hint.

**Why.** Choices are stored in the diagram so that the next conversion makes the same ones. When the
diagram changes, a stored choice can stop fitting; it would then be ignored without anyone noticing.

**Examples.**

```erd violates REL-26
\entity{a}(0,0){A}
\attributes[anchor=north]{a}{*A no}
\entity{b}(8,0){B}
\attributes[anchor=north]{b}{*B no}
\relationship[rm=fold]{r}(4,0){r}
\link{a}{r}{1}
\link{r}{b}{n}
```

```erd follows
\entity{a}(0,0){A}
\attributes[anchor=north]{a}{*A no}
\entity{b}(8,0){B}
\attributes[anchor=north]{b}{*B no}
\relationship[rm=table]{r}(4,0){r}
\link{a}{r}{1}
\link{r}{b}{n}
```
