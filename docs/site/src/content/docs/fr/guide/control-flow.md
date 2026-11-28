---
title: Choix et boucles
description: if, match sur une valeur, while et for.
sidebar:
  order: 3
---

## `if`

```kova
fn main {
    let temperature: Int := 23
    if temperature > 30 {
        print("hot")
    } else if temperature > 15 {
        print("mild")
    } else {
        print("cold")
    }
}
```

```text
mild
```

La condition est un `Bool`, sans parenthèses ; les accolades sont toujours écrites, même pour une
ligne, pour qu'une deuxième ligne ajoutée ne puisse jamais tomber hors du `if` par erreur.

`if` **donne aussi une valeur**, ce qui remplace le `? :` d'autres langages :

```kova
fn sign(n: Int) -> String {
    return if n < 0 { "negative" } else if n = 0 { "zero" } else { "positive" }
}

fn main {
    print(sign(-4))
    print(sign(0))
}
```

```text
negative
zero
```

Un `if` qui donne une valeur a besoin d'un `else` : la valeur doit exister dans tous les cas. Une
branche peut aussi partir au lieu d'en donner une, avec `return`, `break` ou `continue` :

```kova
fn halved(n: Int) -> String {
    let half: Int := if n % 2 = 1 { return "odd" } else { n / 2 }
    return "half is {half}"
}

fn main {
    print(halved(3))
    print(halved(8))
}
```

```text
odd
half is 4
```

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

Un `match` doit couvrir toutes les valeurs : sans `_`, un `match` sur un `Int` est refusé, et deux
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

## `while`

`while` répète tant que sa condition est `true` :

```kova
fn main {
    var n: Int := 1
    while n < 100 {
        n := n * 3
    }
    print(n)
}
```

```text
243
```

## `for` et les intervalles

`for` parcourt un intervalle de nombres, une [liste](/fr/guide/collections/), une map ou un set :

```kova
fn main {
    for i in 0..3 {
        write(i)
    }
    print("")
    for i in 0..=3 {
        write(i)
    }
    print("")
    for i in 1..=3 {
        write(i)
    }
    print("")
    for name in ["Ada", "Alan"] {
        print(name)
    }
}
```

```text
012
0123
123
Ada
Alan
```

- `0..3` s'arrête **avant** 3, ce qui convient aux positions dans une liste (`0..l.length`).
- `0..=3` inclut sa fin, ce qui convient pour compter.
- Un intervalle dont la fin est sous le début est vide : `3..1` n'exécute rien. Les bornes sont
  calculées une fois, avant le premier tour.
- `write` affiche sans passer à la ligne ; `print` passe à la ligne.

Pour avancer d'un autre pas, ou reculer, ajoute `step` et un nombre écrit. Un `step` négatif demande
un début au-dessus de la fin :

```kova
fn main {
    for i in 0..10 step 3 {
        write(i)
    }
    print("")
    for i in 3..=1 step -1 {
        write(i)
    }
    print("")
}
```

```text
0369
321
```

Avec deux noms, `for` donne aussi la place de chaque élément, comptée depuis 0 :

```kova
fn main {
    for i, name in ["Ada", "Alan"] {
        print("{i}: {name}")
    }
}
```

```text
0: Ada
1: Alan
```

### Les intervalles comme valeurs, les tuples séparés

Hors d'un `for`, un intervalle est une `List<Int>` de ses nombres, donc toutes les méthodes de liste
marchent dessus. Dans un `for`, aucune liste n'est créée : `for i in 1..1000000000` ne coûte rien,
alors que `(1..1000000000).length` écrirait vraiment ces nombres en mémoire.

Des parenthèses autour du nom séparent un tuple à chaque tour, avec `_` pour une partie dont tu n'as
pas besoin. Elles marchent aussi dans les formes à deux noms : `for i, (name, _) in people`.

```kova
fn main {
    let squares: List<Int> := (1..=4).map { x: Int => x * x }
    print(squares)

    let people: List<(String, Int)> := [("Ada", 36), ("Alan", 41)]
    for (name, age) in people {
        print("{name}: {age}")
    }
}
```

```text
[1, 4, 9, 16]
Ada: 36
Alan: 41
```

Ces parties sont des copies. Pour changer les éléments, écris `for x in var l` et utilise `x.0`.

## `break` et `continue`

`break` quitte la boucle tout de suite, `continue` passe au tour suivant :

```kova
fn main {
    var total: Int := 0
    for i in 1..=10 {
        if i % 2 = 0 {
            continue
        }
        if i > 7 {
            break
        }
        total += i
    }
    print(total)
}
```

```text
16
```

(1 + 3 + 5 + 7.) `return` quitte toute la fonction, depuis n'importe quelle boucle.
