---
title: Nombres, Bool et Char
description: Int, Float, BigInt, Bool et Char, leurs opérateurs et leurs méthodes.
sidebar:
  order: 3
---

## Les opérateurs

| Opérateur | Sur | Donne |
| --- | --- | --- |
| `+ - *` | `Int`, `Float`, `BigInt` | la somme, la différence, le produit |
| `/` | `Int`, `BigInt` | le quotient, coupé vers zéro (`7 / 2` vaut `3`, `-7 / 2` vaut `-3`) |
| `/` | `Float` | le quotient exact (`7.0 / 2.0` vaut `3.5`) |
| `%` | `Int`, `BigInt` | le reste, du signe du nombre divisé |
| `&`, `\|`, `^` | `Int` | et, ou, ou exclusif, bit par bit : `flags & 4`. |
| `<<`, `>>` | `Int` | décale les bits à gauche ou à droite, `>>` garde le signe : `1 << 3`. Le décalage va de 0 à 63, sinon le programme s'arrête. |
| `-x` | `Int`, `Float`, `BigInt` | l'opposé |
| `= != < <= > >=` | nombres, `Char`, `Bool` (`=`, `!=`) | un `Bool` |
| `&& \|\| !` | `Bool` | et, ou, non ; le côté droit n'est calculé que si besoin |

Les deux côtés d'un opérateur ont le même type : `n.to_float * 1.5`, jamais `n * 1.5`.

Un résultat trop grand pour un `Int` arrête le programme (`dépassement d'entier`), et une division
par zéro aussi, pour `Int`, `BigInt` et `Float`. Le programme ne continue jamais avec une valeur
fausse.

:::caution[Un moins devant un nombre]
Une méthode s'attache plus fort que `-` : `-5.abs` est `-(5.abs)`, donc `-5`. Écris `(-5).abs` pour
`5`, et `(-2.5).floor` pour `-3`.
:::

## Quotient et reste

`/` donne le quotient et `%` le reste d'une division entre nombres entiers : ils vont ensemble,
`a = (a / b) * b + (a % b)`.

```kova
fn main {
    let a: Int := 17
    let b: Int := 5
    print("{a} = {a / b} × {b} + {a % b}")
    print(-7 / 2)
    print(-7 % 2)
}
```

```text
17 = 3 × 5 + 2
-3
-1
```

`%` n'est pas un pourcentage : c'est seulement le reste. On s'en sert surtout pour tester la parité
(`n % 2 = 0`), la divisibilité (`n % 5 = 0`) et pour revenir au début (`index % taille`).

Pour un nombre négatif, `/` coupe vers zéro, donc le reste est négatif aussi (`-7 % 2` vaut `-1`).
La division euclidienne laisse toujours un reste de `0` à `b.abs - 1` ; c'est elle qu'il faut pour
faire le tour d'une List ou d'une horloge avec un nombre qui peut être négatif :

```kova
fn main {
    let (q, r): (Int, Int) := 17.divmod(5)
    print("{q} {r}")
    print((-7).div_euclid(2))
    print((-7).rem_euclid(2))
}
```

```text
3 2
-4
1
```

`a.div_euclid(b)`, `a.rem_euclid(b)` et `a.divmod(b)` (les deux dans un tuple) existent pour `Int`
et pour `BigInt`. `%` ne s'applique pas à un `Float`.

:::tip[Diviser deux entiers pour avoir des décimales]
`5 / 3` entre deux `Int` vaut `1` : une division de nombres entiers donne un nombre entier. Pour
avoir des décimales, transforme les deux côtés en `Float` :

```kova
fn main {
    let a: Int := 5
    let b: Int := 3
    print(a.to_float / b.to_float)
    print((a.to_float / b.to_float).fixed(2))
}
```

```text
1.6666666666666667
1.67
```

Kova ne convertit jamais à ta place, donc `a / b.to_float` est refusé : les deux côtés doivent être
des `Float`. `x.fixed(2)` écrit le nombre avec 2 décimales, sous forme de texte.
:::

## `Int`

Un nombre entier de 64 bits, de −9 223 372 036 854 775 808 à 9 223 372 036 854 775 807. S'écrit
`42`, `-7`, `1_000_000` (les `_` sont ignorés), `0xff` (hexadécimal).

| Méthode | Donne |
| --- | --- |
| `n.abs -> Int` | la valeur sans son signe. |
| `n.min(other: Int) -> Int` | le plus petit des deux. |
| `n.max(other: Int) -> Int` | le plus grand des deux. |
| `n.pow(e: Int) -> Int` | `n` à la puissance `e` ; `e` ne doit pas être négatif. |
| `n.div_euclid(autre: Int) -> Int`, `n.rem_euclid(autre: Int) -> Int` | le quotient et le reste de la division euclidienne : le reste n'est jamais négatif. |
| `n.divmod(autre: Int) -> (Int, Int)` | les deux à la fois : `17.divmod(5)` vaut `(3, 2)`. |
| `n.gcd(autre: Int) -> Int` | le plus grand nombre qui divise les deux (`12.gcd(18)` vaut `6`). |
| `n.factorial -> Int` | `1 * 2 * … * n` (`5.factorial` vaut `120`) ; au-delà de `20` ça déborde : utilisez un `BigInt`. |
| `n.to_float -> Float` | le même nombre en `Float`. |
| `n.to_bigint -> BigInt` | le même nombre en `BigInt`. |
| `n.to_char -> Char?` | le caractère dont le code Unicode est `n` (`65.to_char` est `'A'`), `none` s'il n'y en a pas. |
| `n.to_string -> String` | ses chiffres. |

```kova
fn main {
    print((-5).abs)
    print(3.min(8))
    print(2.pow(10))
    print(7.to_float / 2.0)
    print(65.to_char)
}
```

```text
5
3
1024
3.5
'A'
```

## `Float`

Un nombre à virgule, 64 bits (`double` IEEE 754), environ 15 à 17 chiffres significatifs. S'écrit
`3.14`, `2.0`, `1e-3`. Un nombre entier écrit dans le code devient un `Float` là où on en attend
un : `let x: Float := 2`.

| Méthode | Donne |
| --- | --- |
| `x.abs -> Float` | la valeur sans son signe. |
| `x.min(other: Float) -> Float`, `x.max(other: Float) -> Float` | le plus petit, le plus grand. |
| `x.floor -> Int` | le plus grand entier inférieur ou égal (`(-2.5).floor` vaut `-3`). |
| `x.ceil -> Int` | le plus petit entier supérieur ou égal. |
| `x.round -> Int` | l'entier le plus proche, les demis loin de zéro (`2.5.round` vaut `3`). |
| `x.round(digits: Int) -> Float` | la valeur gardée à `digits` décimales (`3.14159.round(2)` vaut `3.14`). |
| `x.fixed(digits: Int) -> String` | un texte avec exactement `digits` décimales (`2.5.fixed(2)` donne `2.50`) : la façon d'afficher des prix et des mesures. |
| `x.to_int -> Int` | la partie entière, coupée vers zéro (`(-2.7).to_int` vaut `-2`). |
| `x.sqrt -> Float` | la racine carrée (`NaN` pour un nombre négatif). |
| `x.pow(e: Int) -> Float`, `x.pow(e: Float) -> Float` | `x` à la puissance `e`. |
| `x.exp -> Float`, `x.ln -> Float`, `x.log10 -> Float` | e puissance `x`, le logarithme népérien, le logarithme décimal. |
| `x.sin`, `x.cos`, `x.tan -> Float` | la trigonométrie, `x` en radians. |
| `x.asin`, `x.acos`, `x.atan -> Float` | les fonctions réciproques, en radians. |
| `y.atan2(x: Float) -> Float` | l'angle du point (`x`, `y`), en radians, de `-pi` à `pi`. |
| `x.sinh`, `x.cosh`, `x.tanh -> Float` | les fonctions hyperboliques. |
| `x.log2 -> Float` | le logarithme en base 2. |
| `x.hypot(y: Float) -> Float` | la racine carrée de `x² + y²`. |
| `Float.e -> Float` | le nombre d'Euler, à côté de `Float.pi`. |
| `Float.pi -> Float` | π, 3.141592653589793. |
| `x.to_string -> String` | son texte exact le plus court : `0.1` reste `0.1`. |

`x.floor`, `x.ceil`, `x.round` et `x.to_int` arrêtent le programme quand le résultat ne tient pas
dans un `Int`.

```kova
fn main {
    let r: Float := 2.0
    print(Float.pi * r.pow(2))
    print(2.0.sqrt)
    print((Float.pi / 2.0).sin)
    print(1.0.exp)
    print(3.7.round)
}
```

```text
12.566370614359172
1.4142135623730951
1.0
2.718281828459045
4
```

Chacune donne les mêmes chiffres sur chaque système, compilée ou lancée : Kova les calcule
lui-même, correctement arrondies là où ça compte (`exp`, `ln`, `log10`, `pow`), au lieu de les
demander au système, dont les bibliothèques diffèrent sur le dernier chiffre.

## `BigInt`

Un nombre entier sans limite, pour ce qui ne tient pas en 64 bits : factorielles, cryptographie,
comptes exacts. Un nombre trop grand pour un `Int`, écrit dans le code, est un `BigInt` ; un plus
petit devient un `BigInt` là où on en attend un.

| Méthode | Donne |
| --- | --- |
| `b.pow(e: Int) -> BigInt` | `b` puissance `e` (`2.to_bigint.pow(100)` vaut `1267650600228229401496703205376`). |
| `b.abs -> BigInt` | la valeur sans son signe. |
| `b.min(autre: BigInt)`, `b.max(autre: BigInt) -> BigInt` | le plus petit, le plus grand. |
| `b.div_euclid(autre)`, `b.rem_euclid(autre)`, `b.divmod(autre)` | la division euclidienne, comme pour `Int`. |
| `b.gcd(autre: BigInt) -> BigInt` | le plus grand nombre qui divise les deux. |
| `b.factorial -> BigInt` | `1 * 2 * … * b` (`25.to_bigint.factorial` vaut `15511210043330985984000000`). |
| `b.to_int -> Int?` | le même nombre en `Int`, `none` s'il ne tient pas. |
| `b.to_string -> String` | ses chiffres. |

Les opérateurs `+ - * / %`, les comparaisons et `-b` marchent sur les `BigInt`, et `n.to_bigint`
transforme un `Int` en `BigInt`.

```kova
fn main {
    var f: BigInt := 1
    for i in 1..=30 {
        f := f * i.to_bigint
    }
    print(f)
    print(f.to_int)
}
```

```text
265252859812191058636308480000000
none
```

## `Bool`

`true` ou `false`. `&&`, `||` et `!` les combinent ; `if` et `while` les prennent. `b.to_string`
vaut `"true"` ou `"false"`.

## `Char`

Un caractère Unicode, écrit entre apostrophes : `'a'`, `'é'`, `'\n'`. Un `String` en est fait
(`s.chars`).

| Méthode | Donne |
| --- | --- |
| `c.to_int -> Int` | son code Unicode (`'A'.to_int` vaut `65`). |
| `c.is_letter -> Bool` | une lettre de n'importe quel alphabet (`'é'`, `'я'`). |
| `c.is_digit -> Bool` | un chiffre de `0` à `9`. |
| `c.is_space -> Bool` | une espace, une tabulation, un saut de ligne… |
| `c.is_upper -> Bool`, `c.is_lower -> Bool` | une lettre majuscule ou minuscule. |
| `c.to_upper -> Char`, `c.to_lower -> Char` | la même lettre dans l'autre casse. |
| `c.to_string -> String` | un texte de ce seul caractère. |

Les caractères se comparent par leurs codes : `'a' < 'b'`.

## Chaque nombre a aussi

- `x.clone` : une copie (pour les nombres, la valeur elle-même) ;
- `x.to_string` : le texte que `print` écrit.
