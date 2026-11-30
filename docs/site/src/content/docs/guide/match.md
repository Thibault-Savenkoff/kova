---
title: "match: choosing between values"
description: match on numbers, texts and ranges, with open ranges, several values at once and a name for the rest.
sidebar:
  order: 3.5
---

## `match` on a value

When a value is compared with several possibilities, `match` lists them, one per line, each
followed by `=>` and what to do. Cases may be numbers, texts, characters, ranges, or several
of them separated by commas; `_` is anything else:

```kova
fn size(n: Int) -> String {
    return match n {
        0 => "none"
        1..=9 => "small"
        10, 20, 30 => "round"
        _ => "big"
    }
}

fn main {
    print(size(4))
    print(size(20))
    print(size(512))
    match "stop" {
        "go" => print("going")
        "stop" => print("stopping")
        _ => print("unknown")
    }
}
```

```text
small
round
big
stopping
```

A `match` must cover every value: without `_` (or ranges that hold every `Int`, see below), a `match` on an `Int` is refused, and two cases
that overlap (`1..=9` and `5`) are refused too, since the second one could never be reached.
`match` really shines with [enums](/guide/enums-and-match/), where the compiler knows every case.

A range may leave one end open: `90..` means 90 and anything above, `..=69` means 69 and anything
below (`..69` stops before 69). That is how to write "at least" and "at most":

```kova
fn grade(score: Int) -> String {
    return match score {
        90.. => "A"
        70..=89 => "B"
        _ => "C"
    }
}

fn main {
    print(grade(95))
    print(grade(70))
    print(grade(12))
}
```

```text
A
B
C
```

When the ranges together hold every `Int`, no `_` is needed: the compiler adds them up. If a gap
is left, the error names the first values missing (`no case holds 70 to 89`).

```kova
fn sign(n: Int) -> String {
    return match n {
        ..=-1 => "negative"
        0 => "zero"
        1.. => "positive"
    }
}

fn main {
    print(sign(-4))
    print(sign(0))
    print(sign(9))
}
```

```text
negative
zero
positive
```

The last case may be a new name instead of `_`: it takes every other value and names it.

```kova
fn main {
    for n in [0, 7] {
        match n {
            0 => print("zero")
            other => print("{other} is not zero")
        }
    }
}
```

```text
zero
7 is not zero
```

A name that already exists is refused there: `limit =>` would look like "equal to `limit`", which
it is not. Compare with `if n = limit` instead.

### Several values at once

To decide on two values together, `match` a tuple of them. Each case is a tuple too, whose parts
are values, ranges, `_`, or names that receive the part:

```kova
fn route(method: String, parts: List<String>) -> String {
    return match (method, parts.length) {
        ("GET", 2) => "the list"
        ("GET", 3) => "note {parts[2]}"
        ("POST", 2) => "a new note"
        (m, 2..=3) => "{m} is not allowed here"
        (_, n) => "no page with {n} parts"
    }
}

fn main {
    print(route("GET", "/notes".split("/")))
    print(route("GET", "/notes/7".split("/")))
    print(route("DELETE", "/notes".split("/")))
    print(route("GET", "/a/b/c".split("/")))
}
```

```text
the list
note 7
DELETE is not allowed here
no page with 4 parts
```

The cases are tried in order, and the first that fits wins. The last one must take every value:
`_`, or a tuple of names and `_` like `(_, n)`. Each part of the `match` is a copy, so `method`
is still there after it.
