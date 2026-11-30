---
title: "match : choisir entre des valeurs"
description: match sur des nombres, des textes et des intervalles, intervalles ouverts, plusieurs valeurs à la fois et un nom pour le reste.
sidebar:
  order: 3.5
---

## `match` sur une valeur

Quand une valeur est comparée à plusieurs possibilités, `match` les liste, une par ligne, chacune
suivie de `=>` et de ce qu'il faut faire. Les cas peuvent être des nombres, des textes, des
caractères, des intervalles, ou plusieurs d'entre eux séparés par des virgules ; `_` est tout le
reste :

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

Un `match` doit couvrir toutes les valeurs : sans `_` (ou des intervalles qui contiennent tous les `Int`, voir plus bas), un `match` sur un `Int` est refusé, et deux
cas qui se recouvrent (`1..=9` et `5`) aussi, puisque le second ne pourrait jamais être atteint.
`match` brille vraiment avec les [enums](/fr/guide/enums-and-match/), dont le compilateur connaît
chaque cas.

Un intervalle peut rester ouvert d'un côté : `90..` veut dire 90 et tout ce qui est au-dessus,
`..=69` veut dire 69 et tout ce qui est en dessous (`..69` s'arrête avant 69). C'est ainsi qu'on
écrit « au moins » et « au plus » :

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

Quand les intervalles contiennent ensemble tous les `Int`, `_` n'est plus nécessaire : le
compilateur les additionne. S'il reste un trou, l'erreur nomme les premières valeurs oubliées
(`aucun cas ne contient 70 à 89`).

```kova
fn sign(n: Int) -> String {
    return match n {
        ..=-1 => "négatif"
        0 => "zéro"
        1.. => "positif"
    }
}

fn main {
    print(sign(-4))
    print(sign(0))
    print(sign(9))
}
```

```text
négatif
zéro
positif
```

Le dernier cas peut être un nouveau nom au lieu de `_` : il prend toutes les autres valeurs et les
nomme.

```kova
fn main {
    for n in [0, 7] {
        match n {
            0 => print("zéro")
            other => print("{other} n'est pas zéro")
        }
    }
}
```

```text
zéro
7 n'est pas zéro
```

Un nom qui existe déjà y est refusé : `limit =>` ressemblerait à « égal à `limit` », ce qu'il n'est
pas. Compare plutôt avec `if n = limit`.

### Plusieurs valeurs à la fois

Pour décider sur deux valeurs ensemble, fais un `match` sur un tuple. Chaque cas est aussi un tuple,
dont les parties sont des valeurs, des intervalles, `_`, ou des noms qui reçoivent la partie :

```kova
fn route(method: String, parts: List<String>) -> String {
    return match (method, parts.length) {
        ("GET", 2) => "la liste"
        ("GET", 3) => "la note {parts[2]}"
        ("POST", 2) => "une nouvelle note"
        (m, 2..=3) => "{m} n'est pas permis ici"
        (_, n) => "pas de page en {n} parties"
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
la liste
la note 7
DELETE n'est pas permis ici
pas de page en 4 parties
```

Les cas sont essayés dans l'ordre, et le premier qui convient gagne. Le dernier doit prendre toutes
les valeurs : `_`, ou un tuple de noms et de `_` comme `(_, n)`. Chaque partie du `match` est une
copie, donc `method` est toujours là après.
