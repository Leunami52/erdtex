+++
id = "NF-3"
title = "First normal form"
kind = "meaning"
applies = ["relation", "attribute"]
see = ["NF-4", "REL-3"]
+++
**Rule.** A relation is in *first normal form* (1NF) if every value is a single, atomic value.

**Why.** Every relation the program makes is in 1NF: a multi-valued attribute gets a relation of its
own with one row per value (REL-3), and a composite attribute is stored as its parts' columns. The
higher normal forms build on it.

**Examples.**

```erd converts
\entity{p}(0,0){Person}
\attributes{p}{*PID, address{street, town}, \{Phone\}}
```

```relations result
Person : {(_PID_, street, town)}
PersonPhone : {(_/PID/_, _Phone_)}
```
