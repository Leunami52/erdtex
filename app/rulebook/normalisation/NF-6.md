+++
id = "NF-6"
title = "Boyce-Codd normal form"
kind = "hint"
fix = "Normalise…"
applies = ["relation", "entity type", "functional dependency"]
see = ["NF-5"]
+++
**Rule.** A relation **should** be in *Boyce-Codd normal form* (BCNF): the left side of every
FD that isn't trivial is a superkey (a hint).

**What the program does.** A hint, *"… is in 3NF, not BCNF: Zip -> City (Zip determines City but isn't
a key)"*, at the element of the FD, with the fix *Normalise…*.

**Why.** In 3NF a non-key may still determine a part of a key. An address is identified by its street
and city, and the zip code fixes the city: each street of a zip area repeats its city. The cure
splits off the zip area (Zip, City) and identifies an address by its street within it; the FD
`Street, City -> Zip` is then no longer kept by a key, which is why 3NF is often where one stops.

**Examples.**

```erd violates NF-6
\entity{a}(0,0){Address}
\attributes{a}{*Street, *City, Zip}
\fd{a}{Zip -> City}
```

```erd follows
\entity{z}(0,0){Zip area}
\attributes[anchor=west]{z}{*Zip, City}
\relationship[dependency=Id]{in}(4,0){in}
\entity[weak]{a}(8,0){Address}
\attributes{a}{*Street}
\link{z}{in}{1}
\link[double]{in}{a}{n}
```
