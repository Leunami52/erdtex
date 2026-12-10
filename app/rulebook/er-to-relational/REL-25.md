+++
id = "REL-25"
title = "Unique together"
kind = "conversion"
applies = ["attribute", "attribute list", "Chen attribute", "relation"]
see = ["REL-24", "REL-5", "ER-34"]
+++
**Rule.** The attributes of an element with the same unique group (`[unique=address]`) **become** one
`UNIQUE` constraint over their columns together.

**Conditions.**

- In a list: `Street [unique=address], Town [unique=address]`; a Chen attribute: `unique=address`.
  `unique` alone (or `+` in a list) stays a candidate key of its own.
- A group belongs to one element: the same group name on two entity types makes two constraints.
- The columns come in the order of the attributes. As with every candidate key apart from the primary
  key, NULL stays allowed unless the attributes are also marked `!`.

**Why.** A candidate key may consist of several attributes, none of which is unique on its own: a street
and a town together, a first and a last name together.

**Examples.**

```erd converts
\entity{customer}(0,0){Customer}
\attributes{customer}{*Customer no, First name [unique=name], Last name [unique=name]}
```

```relations result
Customer : {(_CustomerNo_, FirstName, LastName)}
```
