// The course: chapters of lessons, each written once for both languages.
// Every `solution` is run by `npm run build` (scripts/check-lessons.mjs) through the real compiler, and
// must print exactly `expect`: a change of the language that breaks a lesson fails the build.
//
// Text: a string is a paragraph (`code` and **bold** are understood); `{ code: "…" }` is a code block.
// `starter` is what the learner sees; `solution` is revealed on demand.

import { moreChapters } from './lessons-more.js';

const T = (en, fr) => ({ en, fr });

const base = [
  {
    id: 'first',
    title: T('First steps', 'Premiers pas'),
    blurb: T('Make the computer say something, and learn to read what it says back.', 'Faire parler l’ordinateur, et apprendre à lire ce qu’il répond.'),
    lessons: [
      {
        id: 'hello',
        title: T('Hello, Kova', 'Bonjour, Kova'),
        text: {
          en: [
            'Every Kova program starts in `fn main`: the function the computer runs first. Between its braces, you write instructions, one per line.',
            '`print` shows a text on the screen. A text is written between double quotes.',
            { code: 'fn main {\n    print("Hello, world!")\n}' },
          ],
          fr: [
            'Tout programme Kova commence dans `fn main` : la fonction que l’ordinateur exécute en premier. Entre ses accolades, on écrit des instructions, une par ligne.',
            '`print` affiche un texte à l’écran. Un texte s’écrit entre guillemets.',
            { code: 'fn main {\n    print("Hello, world!")\n}' },
          ],
        },
        task: T('Make the program print `Hello, Kova!`', 'Fais afficher `Hello, Kova!` au programme.'),
        starter: T('fn main {\n    // write your line here\n}\n', 'fn main {\n    // écris ta ligne ici\n}\n'),
        solution: 'fn main {\n    print("Hello, Kova!")\n}\n',
        expect: 'Hello, Kova!',
        hints: [
          T('Inside the braces, call `print` with the text between parentheses.', 'Dans les accolades, appelle `print` avec le texte entre parenthèses.'),
          T('A text is written between double quotes, and must be exactly the one asked: capital letters and punctuation included.', 'Un texte s’écrit entre guillemets, et doit être exactement celui demandé : majuscules et ponctuation comprises.'),
        ],
      },
      {
        id: 'lines',
        title: T('Several lines, some arithmetic', 'Plusieurs lignes, un peu de calcul'),
        text: {
          en: [
            'A program runs its lines from top to bottom. Each `print` writes one line.',
            'Kova also computes: `+ - * /` work as in school, and what you print can be a calculation instead of a text.',
            { code: 'fn main {\n    print("Ada")\n    print(8 + 5)\n}' },
          ],
          fr: [
            'Un programme exécute ses lignes de haut en bas. Chaque `print` écrit une ligne.',
            'Kova calcule aussi : `+ - * /` fonctionnent comme à l’école, et ce qu’on affiche peut être un calcul plutôt qu’un texte.',
            { code: 'fn main {\n    print("Ada")\n    print(8 + 5)\n}' },
          ],
        },
        task: T('Print the answer to everything: first the text `The answer`, then the result of `6 * 7`.', 'Affiche d’abord le texte `La réponse`, puis le résultat de `6 * 7`.'),
        starter: 'fn main {\n    \n}\n',
        solution: T('fn main {\n    print("The answer")\n    print(6 * 7)\n}\n', 'fn main {\n    print("La réponse")\n    print(6 * 7)\n}\n'),
        expect: T('The answer\n42', 'La réponse\n42'),
        needs: [{ re: '\\d\\s*\\*\\s*\\d', say: T('Use a calculation (`6 * 7`), not its result.', 'Utilise un calcul (`6 * 7`), pas son résultat.') }],
        hints: [
          T('Two `print` lines, one under the other.', 'Deux lignes `print`, l’une sous l’autre.'),
          T('A text goes between quotes, a calculation does not: what the second `print` shows is not a text.', 'Un texte se met entre guillemets, un calcul non : ce que montre le second `print` n’est pas un texte.'),
        ],
      },
      {
        id: 'error',
        title: T('Reading an error', 'Lire une erreur'),
        text: {
          en: [
            'Errors are normal, and Kova’s are written to help. Here is a program with a mistake:',
            { code: 'fn main {\n    let price := 5\n    print(price)\n}', run: true },
            'Read it from top to bottom: the first line says what is wrong, `-->` gives the exact place (line 2, column 9), the drawing underlines the culprit, and the line `= help:` often says what to write.',
            'Kova asks you to **write the type** of every variable, here `Int` for whole numbers. Types are the most useful thing to know about a name, so they are written where the name is born.',
            { code: 'let price: Int := 5' },
          ],
          fr: [
            'Les erreurs sont normales, et celles de Kova sont écrites pour aider. Voici un programme avec une faute :',
            { code: 'fn main {\n    let price := 5\n    print(price)\n}', run: true },
            'Lis-la de haut en bas : la première ligne dit ce qui ne va pas, `-->` donne l’endroit exact (ligne 2, colonne 9), le dessin souligne le coupable, et la ligne `= aide :` dit souvent quoi écrire.',
            'Kova demande d’**écrire le type** de chaque variable, ici `Int` pour les nombres entiers. Le type est ce qu’il y a de plus utile à savoir sur un nom : on l’écrit là où le nom naît.',
            { code: 'let price: Int := 5' },
          ],
        },
        task: T('Fix the program so that it prints `5`. The error tells you what to write.', 'Corrige le programme pour qu’il affiche `5`. L’erreur te dit quoi écrire.'),
        starter: 'fn main {\n    let x := 5\n    print(x)\n}\n',
        solution: 'fn main {\n    let x: Int := 5\n    print(x)\n}\n',
        expect: '5',
        checks: [[['let x: Int := 5', 'let x: Int := 9']]],
        hints: [
          T('Look at the line `= help:` in the error: it gives the fix.', 'Regarde la ligne `= aide :` de l’erreur : elle donne la correction.'),
          T('The type of a whole number is `Int`: it goes after the name, separated by a colon.', 'Le type d’un nombre entier est `Int` : il se met après le nom, séparé par deux-points.'),
        ],
      },
    ],
  },
  {
    id: 'values',
    title: T('Values and variables', 'Valeurs et variables'),
    blurb: T('Name things, change them, and keep numbers and texts apart.', 'Donner des noms, modifier, et ne pas mélanger nombres et textes.'),
    lessons: [
      {
        id: 'let-var',
        title: T('let and var', 'let et var'),
        text: {
          en: [
            'A variable is a labelled box: the label is its name, and inside is a value. You create it with a keyword:',
            '`let` creates a sealed box: the value inside never changes. `var` creates a box you can reopen to put another value in (`var` for “variable”). Use `let` by default, and `var` only for what must change.',
            'Two signs, never confused: `:=` **gives** a value, `=` **compares** two values. (There is no `==` in Kova: one less way to make a classic mistake.)',
            { code: 'fn main {\n    let name: String := "Ada"\n    var age: Int := 36\n    age := age + 1\n    print("{name} is {age}")\n}' },
            'Between braces inside a text, `{age}` is replaced by the value: it is called interpolation.',
          ],
          fr: [
            'Une variable est une boîte étiquetée : l’étiquette est son nom, et dedans il y a une valeur. On la crée avec un mot-clé :',
            '`let` crée une boîte scellée : la valeur dedans ne change jamais. `var` crée une boîte qu’on peut rouvrir pour y mettre une autre valeur (`var` comme « variable »). Prends `let` par défaut, et `var` seulement pour ce qui doit changer.',
            'Deux signes qu’on ne confond jamais : `:=` **donne** une valeur, `=` **compare** deux valeurs. (Il n’y a pas de `==` en Kova : une façon de moins de faire une erreur classique.)',
            { code: 'fn main {\n    let name: String := "Ada"\n    var age: Int := 36\n    age := age + 1\n    print("{name} is {age}")\n}' },
            'Dans un texte, `{age}` entre accolades est remplacé par la valeur : c’est l’interpolation.',
          ],
        },
        task: T('`points` starts at 10. Add 5 to it with `+=`, then print `Points: 15` using interpolation.', '`points` vaut 10 au départ. Ajoute 5 avec `+=`, puis affiche `Points: 15` avec l’interpolation.'),
        starter: 'fn main {\n    var points: Int := 10\n    \n}\n',
        solution: 'fn main {\n    var points: Int := 10\n    points += 5\n    print("Points: {points}")\n}\n',
        expect: 'Points: 15',
        checks: [[['var points: Int := 10', 'var points: Int := 20']]],
        hints: [
          T('There is a short form that adds to a variable and stores the result in it: `+=`.', 'Il existe une forme courte qui ajoute à une variable et range le résultat dedans : `+=`.'),
          T('To put a variable inside a text, wrap its name in braces: `"… {name}"`.', 'Pour mettre une variable dans un texte, entoure son nom d’accolades : `"… {nom}"`.'),
        ],
      },
      {
        id: 'numbers',
        title: T('Whole numbers and decimals', 'Entiers et décimaux'),
        text: {
          en: [
            '`Int` is for whole numbers, `Float` for numbers with a fraction. They never mix by themselves: `7 / 2` between two `Int`s is `3`, the fraction is cut.',
            'To compute with decimals, convert on purpose with `.to_float`. A number written directly in the code (`2.0`) is already a `Float`.',
            { code: 'fn main {\n    print(7 / 2)\n    let n: Int := 7\n    print(n.to_float / 2.0)\n}' },
          ],
          fr: [
            '`Int` sert aux nombres entiers, `Float` aux nombres à virgule. Ils ne se mélangent jamais tout seuls : `7 / 2` entre deux `Int` vaut `3`, la fraction est coupée.',
            'Pour calculer avec des décimaux, on convertit exprès avec `.to_float`. Un nombre écrit directement (`2.0`) est déjà un `Float`.',
            { code: 'fn main {\n    print(7 / 2)\n    let n: Int := 7\n    print(n.to_float / 2.0)\n}' },
          ],
        },
        task: T('Compute the average of `a` and `b` as a `Float` and print it. It must be `4.5`.', 'Calcule la moyenne de `a` et `b` en `Float` et affiche-la. Elle doit valoir `4.5`.'),
        starter: 'fn main {\n    let a: Int := 7\n    let b: Int := 2\n    let average: Float := 0.0\n    print(average)\n}\n',
        solution: 'fn main {\n    let a: Int := 7\n    let b: Int := 2\n    let average: Float := (a.to_float + b.to_float) / 2.0\n    print(average)\n}\n',
        expect: '4.5',
        checks: [[['let a: Int := 7', 'let a: Int := 10'], ['let b: Int := 2', 'let b: Int := 4']], [['let a: Int := 7', 'let a: Int := 1']]],
        hints: [
          T('Kova never mixes `Int` and `Float`: a `Float` must be in play before you divide (there is a `to_…` method).', 'Kova ne mélange jamais `Int` et `Float` : il faut qu’un `Float` soit en jeu avant de diviser (il existe une méthode `to_…`).'),
          T('Add them first, in parentheses, then divide by a `Float` number.', 'Additionne-les d’abord, entre parenthèses, puis divise par un nombre `Float`.'),
        ],
      },
      {
        id: 'texts',
        title: T('Working with texts', 'Travailler avec les textes'),
        text: {
          en: [
            'A text (`String`) has **methods**: actions written after a dot. `"kova".to_upper` gives `"KOVA"`. Methods that need nothing extra are written without parentheses.',
            'You can chain them: `name.trim.to_upper` removes the spaces around, then turns the text into capitals.',
            { code: 'fn main {\n    let word: String := "  Kova  "\n    print(word.trim.to_lower)\n    print("{word.trim} has {word.trim.length} letters")\n}' },
          ],
          fr: [
            'Un texte (`String`) a des **méthodes** : des actions écrites après un point. `"kova".to_upper` donne `"KOVA"`. Une méthode qui n’a besoin de rien s’écrit sans parenthèses.',
            'On peut les enchaîner : `name.trim.to_upper` retire les espaces autour, puis met le texte en majuscules.',
            { code: 'fn main {\n    let word: String := "  Kova  "\n    print(word.trim.to_lower)\n    print("{word.trim} has {word.trim.length} letters")\n}' },
          ],
        },
        task: T('Print `city` in capitals, then its number of characters.', 'Affiche `city` en majuscules, puis son nombre de caractères.'),
        starter: 'fn main {\n    let city: String := "Montpellier"\n    \n}\n',
        solution: 'fn main {\n    let city: String := "Montpellier"\n    print(city.to_upper)\n    print(city.length)\n}\n',
        expect: 'MONTPELLIER\n11',
        checks: [[['"Montpellier"', '"Paris"']]],
        hints: [
          T('One method turns a text into capitals, another counts its characters: see the String page of the documentation.', 'Une méthode met un texte en majuscules, une autre compte ses caractères : regarde la page String de la documentation.'),
        ],
      },
    ],
  },
  {
    id: 'decisions',
    title: T('Making decisions', 'Prendre des décisions'),
    blurb: T('Programs choose. Learn if, comparisons and match.', 'Un programme choisit. Découvre if, les comparaisons et match.'),
    lessons: [
      {
        id: 'if',
        title: T('if and else', 'if et else'),
        text: {
          en: [
            '`if` runs a block only when its condition is true. Add `else if` and `else` for the other cases. Conditions use `=` to compare, `<`, `>`, `<=`, `>=`, `!=`, and `&&` (and), `||` (or), `!` (not).',
            { code: 'fn main {\n    let temperature: Int := 23\n    let raining: Bool := true\n    if temperature > 30 {\n        print("hot")\n    } else {\n        print("not hot")\n    }\n    if temperature > 15 && raining {\n        print("mild and wet")\n    }\n}' },
          ],
          fr: [
            '`if` exécute un bloc seulement quand sa condition est vraie. Ajoute `else if` et `else` pour les autres cas. Les conditions comparent avec `=`, `<`, `>`, `<=`, `>=`, `!=`, et combinent avec `&&` (et), `||` (ou), `!` (non).',
            { code: 'fn main {\n    let temperature: Int := 23\n    let raining: Bool := true\n    if temperature > 30 {\n        print("hot")\n    } else {\n        print("not hot")\n    }\n    if temperature > 15 && raining {\n        print("mild and wet")\n    }\n}' },
          ],
        },
        task: T('Print `adult` if `age` is 18 or more, `teen` if it is 13 or more, and `child` otherwise. With `age` at 15, the program must print `teen`.', 'Affiche `adulte` si `age` vaut 18 ou plus, `ado` à partir de 13, et `enfant` sinon. Avec `age` à 15, le programme doit afficher `ado`.'),
        starter: 'fn main {\n    let age: Int := 15\n    \n}\n',
        solution: T('fn main {\n    let age: Int := 15\n    if age >= 18 {\n        print("adult")\n    } else if age >= 13 {\n        print("teen")\n    } else {\n        print("child")\n    }\n}\n', 'fn main {\n    let age: Int := 15\n    if age >= 18 {\n        print("adulte")\n    } else if age >= 13 {\n        print("ado")\n    } else {\n        print("enfant")\n    }\n}\n'),
        expect: T('teen', 'ado'),
        checks: [[['let age: Int := 15', 'let age: Int := 20']], [['let age: Int := 15', 'let age: Int := 5']], [['let age: Int := 15', 'let age: Int := 13']], [['let age: Int := 15', 'let age: Int := 18']]],
        hints: [
          T('Test the highest limit first: the first condition that is true wins.', 'Teste la limite la plus haute en premier : la première condition vraie gagne.'),
          T('Chain the other cases with `else if`, and finish with a plain `else` for everything else.', 'Enchaîne les autres cas avec `else if`, et finis par un simple `else` pour tout le reste.'),
        ],
      },
      {
        id: 'if-value',
        title: T('if that gives a value', 'if qui donne une valeur'),
        text: {
          en: [
            'In Kova, `if` can be a **value**: `if score >= 50 { "pass" } else { "fail" }` is itself a text, so it can be stored in a variable. Both branches must give the same type.',
            { code: 'fn main {\n    let score: Int := 62\n    let verdict: String := if score >= 50 { "pass" } else { "fail" }\n    print(verdict)\n}' },
          ],
          fr: [
            'En Kova, `if` peut être une **valeur** : `if score >= 50 { "pass" } else { "fail" }` est lui-même un texte, qu’on peut ranger dans une variable. Les deux branches donnent le même type.',
            { code: 'fn main {\n    let score: Int := 62\n    let verdict: String := if score >= 50 { "pass" } else { "fail" }\n    print(verdict)\n}' },
          ],
        },
        task: T('`n` is 7. Store `even` or `odd` in `kind` with an `if` value (the rest of a division by 2 is `n % 2`), then print `7 is odd`.', '`n` vaut 7. Range `pair` ou `impair` dans `kind` avec un `if` valeur (le reste d’une division par 2 est `n % 2`), puis affiche `7 est impair`.'),
        starter: T('fn main {\n    let n: Int := 7\n    let kind: String := ""\n    print("{n} is {kind}")\n}\n', 'fn main {\n    let n: Int := 7\n    let kind: String := ""\n    print("{n} est {kind}")\n}\n'),
        solution: T('fn main {\n    let n: Int := 7\n    let kind: String := if n % 2 = 0 { "even" } else { "odd" }\n    print("{n} is {kind}")\n}\n', 'fn main {\n    let n: Int := 7\n    let kind: String := if n % 2 = 0 { "pair" } else { "impair" }\n    print("{n} est {kind}")\n}\n'),
        expect: T('7 is odd', '7 est impair'),
        checks: [[['let n: Int := 7', 'let n: Int := 8']]],
        hints: [
          T('An even number leaves nothing when divided by 2: `%` gives the remainder.', 'Un nombre pair ne laisse rien dans la division par 2 : `%` donne le reste.'),
          T('An `if … else …` is a value: it can sit on the right of `:=`.', 'Un `if … else …` est une valeur : on peut l’écrire à droite de `:=`.'),
        ],
      },
      {
        id: 'match',
        title: T('match: one value, many cases', 'match : une valeur, plusieurs cas'),
        text: {
          en: [
            '`match` compares a value with several patterns and runs the first that fits. A pattern can be a value (`0`), a range (`1..=9`), several values (`10, 20`) or `_` for all the others. A range may leave an end open: `1000..` means 1000 and anything above.',
            { code: 'fn main {\n    let n: Int := 5\n    let size: String := match n {\n        0 => "none"\n        1..=9 => "small"\n        _ => "big"\n    }\n    print(size)\n}' },
            'Like `if`, a `match` is a value: here it is stored in `size`. Here `n` is 5, so the pattern `1..=9` fits and `size` is `"small"`.',
          ],
          fr: [
            '`match` compare une valeur à plusieurs motifs et exécute le premier qui convient. Un motif peut être une valeur (`0`), un intervalle (`1..=9`), plusieurs valeurs (`10, 20`) ou `_` pour tous les autres. Un intervalle peut rester ouvert : `1000..` veut dire 1000 et tout ce qui est au-dessus.',
            { code: 'fn main {\n    let n: Int := 5\n    let size: String := match n {\n        0 => "none"\n        1..=9 => "small"\n        _ => "big"\n    }\n    print(size)\n}' },
            'Comme `if`, un `match` est une valeur : ici elle est rangée dans `size`. Ici `n` vaut 5, donc le motif `1..=9` convient et `size` vaut `"small"`.',
          ],
        },
        task: T('`score` is 83. Fill in the `match` so that 90 or more gives `A`, 80 to 89 `B`, 70 to 79 `C`, and anything else `F`, then print the grade.', '`score` vaut 83. Complète le `match` : 90 ou plus donne `A`, 80 à 89 `B`, 70 à 79 `C`, et le reste `F`, puis affiche la note.'),
        starter: 'fn main {\n    let score: Int := 83\n    let grade: String := match score {\n        _ => "F"\n    }\n    print(grade)\n}\n',
        solution: 'fn main {\n    let score: Int := 83\n    let grade: String := match score {\n        90.. => "A"\n        80..=89 => "B"\n        70..=79 => "C"\n        _ => "F"\n    }\n    print(grade)\n}\n',
        expect: 'B',
        checks: [[['let score: Int := 83', 'let score: Int := 95']], [['let score: Int := 83', 'let score: Int := 71']], [['let score: Int := 83', 'let score: Int := 40']], [['let score: Int := 83', 'let score: Int := 90']], [['let score: Int := 83', 'let score: Int := 80']]],
        hints: [
          T('`80..=89` has two ends. What could a range with no end at the top mean?', '`80..=89` a deux bouts. Que pourrait vouloir dire un intervalle sans fin en haut ?'),
          T('One line per grade before the final `_`: the first pattern that fits wins.', 'Une ligne par note avant le `_` final : le premier motif qui convient gagne.'),
        ],
      },
    ],
  },
  {
    id: 'loops',
    title: T('Repeating', 'Répéter'),
    blurb: T('Let the computer do the boring part, a thousand times.', 'Laisser l’ordinateur faire la partie ennuyeuse, mille fois.'),
    lessons: [
      {
        id: 'while',
        title: T('while', 'while'),
        text: {
          en: [
            '`while` repeats its block as long as its condition is true. Something in the block must eventually make the condition false, or the program never ends (the playground stops it after a few seconds).',
            { code: 'fn main {\n    var n: Int := 1\n    while n < 100 {\n        n := n * 3\n    }\n    print(n)\n}' },
          ],
          fr: [
            '`while` répète son bloc tant que sa condition est vraie. Quelque chose dans le bloc doit finir par la rendre fausse, sinon le programme ne s’arrête jamais (ici, il est coupé au bout de quelques secondes).',
            { code: 'fn main {\n    var n: Int := 1\n    while n < 100 {\n        n := n * 3\n    }\n    print(n)\n}' },
          ],
        },
        task: T('Start with 1 coin and double it each day until you have at least 1000. Print how many days it takes (`10`).', 'Pars d’une pièce et double-la chaque jour jusqu’à en avoir au moins 1000. Affiche le nombre de jours (`10`).'),
        starter: 'fn main {\n    var coins: Int := 1\n    var days: Int := 0\n    \n    print(days)\n}\n',
        solution: 'fn main {\n    var coins: Int := 1\n    var days: Int := 0\n    while coins < 1000 {\n        coins := coins * 2\n        days += 1\n    }\n    print(days)\n}\n',
        expect: '10',
        checks: [[['var coins: Int := 1', 'var coins: Int := 3']]],
        hints: [
          T('The loop goes on as long as a condition is true: which one here?', 'La boucle continue tant qu’une condition est vraie : laquelle ici ?'),
          T('Inside, two variables change at each turn: `coins` and `days`.', 'Dedans, deux variables changent à chaque tour : `coins` et `days`.'),
        ],
      },
      {
        id: 'for',
        title: T('for and ranges', 'for et les intervalles'),
        text: {
          en: [
            '`for i in 1..=5` goes through the numbers 1 to 5. `..` stops before the end (`0..3` is 0, 1, 2), `..=` includes it. `step` jumps: `0..10 step 3`.',
            { code: 'fn main {\n    for i in 1..=3 {\n        print(i * i)\n    }\n}' },
            '`for` also walks through a list: `for name in ["Ada", "Alan"] { … }`.',
          ],
          fr: [
            '`for i in 1..=5` parcourt les nombres de 1 à 5. `..` s’arrête avant la fin (`0..3` donne 0, 1, 2), `..=` l’inclut. `step` saute : `0..10 step 3`.',
            { code: 'fn main {\n    for i in 1..=3 {\n        print(i * i)\n    }\n}' },
            '`for` parcourt aussi une liste : `for name in ["Ada", "Alan"] { … }`.',
          ],
        },
        task: T('Add up all the numbers from 1 to 100. The answer is `5050`: the young Gauss found it in seconds.', 'Additionne tous les nombres de 1 à 100. La réponse est `5050` : le jeune Gauss l’a trouvée en quelques secondes.'),
        starter: 'fn main {\n    var total: Int := 0\n    \n    print(total)\n}\n',
        solution: 'fn main {\n    var total: Int := 0\n    for i in 1..=100 {\n        total += i\n    }\n    print(total)\n}\n',
        expect: '5050',
        checks: [[['var total: Int := 0', 'var total: Int := 10']]],
        hints: [
          T('A `for … in` over a range gives each number in turn. Remember that `..=` includes the last one.', 'Un `for … in` sur un intervalle donne chaque nombre à son tour. Rappel : `..=` inclut le dernier.'),
        ],
      },
      {
        id: 'fizzbuzz',
        title: T('Challenge: FizzBuzz', 'Défi : FizzBuzz'),
        text: {
          en: [
            'A classic. Combine `for`, `if` and the remainder `%`. `i % 3 = 0` is true when `i` is a multiple of 3.',
            'Test the combined case first: a number that is a multiple of both 3 and 5 must not fall into the single cases.',
          ],
          fr: [
            'Un classique. Combine `for`, `if` et le reste `%`. `i % 3 = 0` est vrai quand `i` est un multiple de 3.',
            'Teste d’abord le cas combiné : un multiple de 3 et de 5 ne doit pas tomber dans les cas simples.',
          ],
        },
        task: T('For the numbers 1 to 15, print `FizzBuzz` for multiples of 3 and 5, `Fizz` for multiples of 3, `Buzz` for multiples of 5, and the number itself otherwise.', 'Pour les nombres de 1 à 15, affiche `FizzBuzz` pour les multiples de 3 et de 5, `Fizz` pour ceux de 3, `Buzz` pour ceux de 5, et le nombre sinon.'),
        starter: 'fn main {\n    for i in 1..=15 {\n        \n    }\n}\n',
        solution: 'fn main {\n    for i in 1..=15 {\n        if i % 15 = 0 {\n            print("FizzBuzz")\n        } else if i % 3 = 0 {\n            print("Fizz")\n        } else if i % 5 = 0 {\n            print("Buzz")\n        } else {\n            print(i)\n        }\n    }\n}\n',
        expect: '1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz',
        needs: [{ re: '%', say: T('Use `%` to test the multiples.', 'Utilise `%` pour tester les multiples.') }],
        hints: [
          T('A multiple of 15 is a multiple of 3 and of 5: so it must be tested before them.', 'Un multiple de 15 est multiple de 3 et de 5 : il doit donc être testé avant eux.'),
          T('Chain the tests with `else if`, and finish with an `else` that prints the number itself.', 'Enchaîne les tests avec `else if`, et finis par un `else` qui affiche le nombre lui-même.'),
        ],
      },
    ],
  },
  {
    id: 'functions',
    title: T('Functions', 'Fonctions'),
    blurb: T('Give a name to a piece of work, and use it again.', 'Donner un nom à un morceau de travail, et le réutiliser.'),
    lessons: [
      {
        id: 'fn',
        title: T('Writing a function', 'Écrire une fonction'),
        text: {
          en: [
            'A function groups instructions under a name. Its **parameters** are written with their type, and `-> Type` says what it gives back with `return`.',
            { code: 'fn square(x: Int) -> Int {\n    return x * x\n}\n\nfn main {\n    print(square(12))\n}' },
            'A function that gives nothing back has no `->`.',
          ],
          fr: [
            'Une fonction regroupe des instructions sous un nom. Ses **paramètres** s’écrivent avec leur type, et `-> Type` dit ce qu’elle rend avec `return`.',
            { code: 'fn square(x: Int) -> Int {\n    return x * x\n}\n\nfn main {\n    print(square(12))\n}' },
            'Une fonction qui ne rend rien n’a pas de `->`.',
          ],
        },
        task: T('Write `fn is_even(n: Int) -> Bool` that tells whether `n` is even. The program prints `true` then `false`.', 'Écris `fn is_even(n: Int) -> Bool` qui dit si `n` est pair. Le programme affiche `true` puis `false`.'),
        starter: T('// Write is_even here, above main\n\nfn main {\n    print(is_even(10))\n    print(is_even(7))\n}\n', '// Écris is_even ici, au-dessus de main\n\nfn main {\n    print(is_even(10))\n    print(is_even(7))\n}\n'),
        solution: 'fn is_even(n: Int) -> Bool {\n    return n % 2 = 0\n}\n\nfn main {\n    print(is_even(10))\n    print(is_even(7))\n}\n',
        expect: 'true\nfalse',
        checks: [[['is_even(10)', 'is_even(3)']]],
        hints: [
          T('Write the function above `main`: its name, its parameter with its type, and `-> Bool` for its result.', 'Écris la fonction au-dessus de `main` : son nom, son paramètre avec son type, et `-> Bool` pour son résultat.'),
          T('A comparison is already a `Bool`: you can return it directly.', 'Une comparaison est déjà un `Bool` : tu peux la renvoyer directement.'),
        ],
      },
      {
        id: 'recursion',
        title: T('A function that calls itself', 'Une fonction qui s’appelle'),
        text: {
          en: [
            'A function may call itself: this is **recursion**. It always needs a case that stops. The factorial of 5 is `5 × 4 × 3 × 2 × 1`, which is `5 × factorial of 4`; the factorial of 0 is 1.',
            { code: 'fn countdown(n: Int) {\n    if n = 0 {\n        print("go!")\n        return\n    }\n    print(n)\n    countdown(n - 1)\n}' },
            'In this playground the calls may nest a few hundred deep; a program built with `kova build` goes much further.',
          ],
          fr: [
            'Une fonction peut s’appeler elle-même : c’est la **récursivité**. Il faut toujours un cas qui s’arrête. La factorielle de 5 vaut `5 × 4 × 3 × 2 × 1`, soit `5 × la factorielle de 4` ; la factorielle de 0 vaut 1.',
            { code: 'fn countdown(n: Int) {\n    if n = 0 {\n        print("go!")\n        return\n    }\n    print(n)\n    countdown(n - 1)\n}' },
            'Dans ce terrain de jeu, les appels peuvent s’imbriquer sur quelques centaines de niveaux ; un programme construit avec `kova build` va bien plus loin.',
          ],
        },
        task: T('Complete `factorial` and print the factorial of 10 (`3628800`).', 'Complète `factorial` et affiche la factorielle de 10 (`3628800`).'),
        starter: 'fn factorial(n: Int) -> Int {\n    if n = 0 {\n        return 1\n    }\n    return 0\n}\n\nfn main {\n    print(factorial(10))\n}\n',
        solution: 'fn factorial(n: Int) -> Int {\n    if n = 0 {\n        return 1\n    }\n    return n * factorial(n - 1)\n}\n\nfn main {\n    print(factorial(10))\n}\n',
        expect: '3628800',
        checks: [[['factorial(10)', 'factorial(5)']]],
        hints: [
          T('The last line should multiply `n` by something.', 'La dernière ligne doit multiplier `n` par quelque chose.'),
          T('That something is the factorial of `n - 1`.', 'Ce quelque chose est la factorielle de `n - 1`.'),
        ],
      },
    ],
  },
  {
    id: 'collections',
    title: T('Collections', 'Collections'),
    blurb: T('Lists, and how to transform them in one line.', 'Les listes, et comment les transformer en une ligne.'),
    lessons: [
      {
        id: 'list',
        title: T('Lists', 'Les listes'),
        text: {
          en: [
            'A `List<Int>` holds several `Int`s in order. `[1, 2, 3]` writes one, `l[0]` reads the first element (counting starts at 0), `l.add(x)` adds one at the end, `l.length` counts. `l.sorted` gives a sorted copy.',
            { code: 'fn main {\n    var scores: List<Int> := [12, 5, 18]\n    scores.add(7)\n    print(scores)\n    print(scores[0])\n    print(scores.length)\n}' },
          ],
          fr: [
            'Une `List<Int>` contient plusieurs `Int` dans l’ordre. `[1, 2, 3]` en écrit une, `l[0]` lit le premier élément (on compte à partir de 0), `l.add(x)` en ajoute un à la fin, `l.length` compte. `l.sorted` donne une copie triée.',
            { code: 'fn main {\n    var scores: List<Int> := [12, 5, 18]\n    scores.add(7)\n    print(scores)\n    print(scores[0])\n    print(scores.length)\n}' },
          ],
        },
        task: T('Add the numbers 30 and 10 to `temperatures`, then print the list sorted: `[10, 14, 20, 30]`.', 'Ajoute les nombres 30 et 10 à `temperatures`, puis affiche la liste triée : `[10, 14, 20, 30]`.'),
        starter: 'fn main {\n    var temperatures: List<Int> := [20, 14]\n    \n}\n',
        solution: 'fn main {\n    var temperatures: List<Int> := [20, 14]\n    temperatures.add(30)\n    temperatures.add(10)\n    print(temperatures.sorted)\n}\n',
        expect: '[10, 14, 20, 30]',
        checks: [[['[20, 14]', '[5, 3]']]],
        hints: [
          T('`add` puts a value at the end of a list.', '`add` met une valeur à la fin d’une liste.'),
          T('A list has a method that gives a sorted copy of itself.', 'Une liste a une méthode qui renvoie une copie triée d’elle-même.'),
        ],
      },
      {
        id: 'blocks',
        title: T('map, filter, fold', 'map, filter, fold'),
        text: {
          en: [
            'Instead of a loop, a list can transform itself with a **block**: a little function written in braces. `l.map { x: Int => x * 2 }` doubles each element, `l.filter { x: Int => x > 2 }` keeps some, `l.fold(0) { sum: Int, x: Int => sum + x }` folds everything into one value.',
            { code: 'fn main {\n    let l: List<Int> := [1, 2, 3, 4]\n    print(l.map { x: Int => x + 10 })\n    print(l.filter { x: Int => x > 2 })\n    print(l.fold(0) { sum: Int, x: Int => sum + x })\n}', run: true },
          ],
          fr: [
            'Plutôt qu’une boucle, une liste peut se transformer avec un **bloc** : une petite fonction écrite entre accolades. `l.map { x: Int => x * 2 }` double chaque élément, `l.filter { x: Int => x > 2 }` en garde certains, `l.fold(0) { sum: Int, x: Int => sum + x }` replie tout en une seule valeur.',
            { code: 'fn main {\n    let l: List<Int> := [1, 2, 3, 4]\n    print(l.map { x: Int => x + 10 })\n    print(l.filter { x: Int => x > 2 })\n    print(l.fold(0) { sum: Int, x: Int => sum + x })\n}', run: true },
          ],
        },
        task: T('From `numbers`, keep the even ones, square them, and print the list `[4, 16, 36]`.', 'À partir de `numbers`, garde les pairs, mets-les au carré, et affiche la liste `[4, 16, 36]`.'),
        starter: 'fn main {\n    let numbers: List<Int> := [1, 2, 3, 4, 5, 6]\n    \n}\n',
        solution: 'fn main {\n    let numbers: List<Int> := [1, 2, 3, 4, 5, 6]\n    let squares: List<Int> := numbers.filter { x: Int => x % 2 = 0 }.map { x: Int => x * x }\n    print(squares)\n}\n',
        expect: '[4, 16, 36]',
        checks: [[['[1, 2, 3, 4, 5, 6]', '[2, 3, 8]']]],
        hints: [
          T('Keep the even numbers first: `filter` keeps what a condition accepts.', 'Garde d’abord les nombres pairs : `filter` garde ce qu’une condition accepte.'),
          T('Then `map` builds a new list, applying a block to each element.', 'Puis `map` construit une nouvelle liste en appliquant un bloc à chaque élément.'),
        ],
      },
      {
        id: 'map',
        title: T('Maps: counting words', 'Les Map : compter des mots'),
        text: {
          en: [
            'A `Map<String, Int>` associates keys to values. `m["Ana"]` reads one; if the key is missing the answer is `none` (nothing). `m["Ana"] := 31` writes one.',
            '`match` tells the two cases apart: `none` when absent, or a name for the value when present.',
            { code: 'fn main {\n    var ages: Map<String, Int> := ["Ana" := 31]\n    ages["Bo"] := 25\n    match ages["Cy"] {\n        none => print("unknown")\n        n => print(n)\n    }\n}' },
          ],
          fr: [
            'Une `Map<String, Int>` associe des clés à des valeurs. `m["Ana"]` en lit une ; si la clé manque, la réponse est `none` (rien). `m["Ana"] := 31` en écrit une.',
            '`match` distingue les deux cas : `none` quand elle manque, ou un nom pour la valeur quand elle existe.',
            { code: 'fn main {\n    var ages: Map<String, Int> := ["Ana" := 31]\n    ages["Bo"] := 25\n    match ages["Cy"] {\n        none => print("unknown")\n        n => print(n)\n    }\n}' },
          ],
        },
        task: T('Count how many times each word appears in `text` and print the map: `["the" := 3, "cat" := 1, "and" := 2, "dog" := 1, "bird" := 1]`.', 'Compte combien de fois chaque mot apparaît dans `text` et affiche la map : `["the" := 3, "cat" := 1, "and" := 2, "dog" := 1, "bird" := 1]`.'),
        starter: 'fn main {\n    let text: String := "the cat and the dog and the bird"\n    var counts: Map<String, Int> := []\n    for w in text.words {\n        \n    }\n    print(counts)\n}\n',
        solution: 'fn main {\n    let text: String := "the cat and the dog and the bird"\n    var counts: Map<String, Int> := []\n    for w in text.words {\n        match counts[w] {\n            none => counts[w] := 1\n            n => counts[w] := n + 1\n        }\n    }\n    print(counts)\n}\n',
        expect: '["the" := 3, "cat" := 1, "and" := 2, "dog" := 1, "bird" := 1]',
        checks: [[['"the cat and the dog and the bird"', '"a b a"']]],
        hints: [
          T('Reading `counts[w]` gives an optional: it is `none` the first time a word is met.', 'Lire `counts[w]` donne un optionnel : c’est `none` la première fois qu’un mot apparaît.'),
          T('A `match` with two cases: the word is new (start at 1), or already counted (add 1).', 'Un `match` à deux cas : le mot est nouveau (on part de 1), ou déjà compté (on ajoute 1).'),
        ],
      },
    ],
  },
  {
    id: 'types',
    title: T('Your own types', 'Tes propres types'),
    blurb: T('Describe the things your program talks about.', 'Décrire les choses dont parle ton programme.'),
    lessons: [
      {
        id: 'struct',
        title: T('struct: grouping data', 'struct : regrouper des données'),
        text: {
          en: [
            'A `struct` groups named fields into a new type. You build a value with `Name { field := value }` and read it with `value.field`. Functions placed inside the struct are its **methods**: `fn summary(self)` can be called as `dog.summary`.',
            { code: 'struct Dog {\n    name: String\n    age: Int\n\n    fn summary(self) -> String {\n        return "{self.name} ({self.age})"\n    }\n}\n\nfn main {\n    let rex := Dog { name := "Rex", age := 3 }\n    print(rex.summary)\n}' },
          ],
          fr: [
            'Une `struct` regroupe des champs nommés en un nouveau type. On construit une valeur avec `Nom { champ := valeur }` et on la lit avec `valeur.champ`. Les fonctions placées dans la struct sont ses **méthodes** : `fn summary(self)` s’appelle `dog.summary`.',
            { code: 'struct Dog {\n    name: String\n    age: Int\n\n    fn summary(self) -> String {\n        return "{self.name} ({self.age})"\n    }\n}\n\nfn main {\n    let rex := Dog { name := "Rex", age := 3 }\n    print(rex.summary)\n}' },
          ],
        },
        task: T('Add to `Rectangle` a method `area` that gives `width * height`. The program prints `12`.', 'Ajoute à `Rectangle` une méthode `area` qui rend `width * height`. Le programme affiche `12`.'),
        starter: 'struct Rectangle {\n    width: Int\n    height: Int\n\n}\n\nfn main {\n    let r := Rectangle { width := 3, height := 4 }\n    print(r.area)\n}\n',
        solution: 'struct Rectangle {\n    width: Int\n    height: Int\n\n    fn area(self) -> Int {\n        return self.width * self.height\n    }\n}\n\nfn main {\n    let r := Rectangle { width := 3, height := 4 }\n    print(r.area)\n}\n',
        expect: '12',
        checks: [[['width := 3, height := 4', 'width := 5, height := 6']]],
        hints: [
          T('A method is a function written inside the struct, after the fields; its first parameter is `self`.', 'Une méthode est une fonction écrite dans la struct, après les champs ; son premier paramètre est `self`.'),
          T('`self` is the rectangle itself: read its fields with a dot.', '`self` est le rectangle lui-même : on lit ses champs avec un point.'),
        ],
      },
      {
        id: 'enum',
        title: T('enum: one of several shapes', 'enum : une forme parmi plusieurs'),
        text: {
          en: [
            'An `enum` says a value is **one of** several cases, and each case may carry data. `match` then handles every case, and the compiler refuses a program that forgets one.',
            { code: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n        .Rect(w, h) => w * h\n    }\n}' },
            'If a case is forgotten, the compiler says which one:',
            { code: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n    }\n}\n\nfn main {\n    print(area(Shape.Circle(2.0)))\n}', run: true },
          ],
          fr: [
            'Un `enum` dit qu’une valeur est **l’un de** plusieurs cas, et chaque cas peut porter des données. `match` traite alors chaque cas, et le compilateur refuse un programme qui en oublie un.',
            { code: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n        .Rect(w, h) => w * h\n    }\n}' },
            'Si un cas est oublié, le compilateur dit lequel :',
            { code: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n    }\n}\n\nfn main {\n    print(area(Shape.Circle(2.0)))\n}', run: true },
          ],
        },
        task: T('Add a `Triangle(base: Float, height: Float)` case. Its area is `base * height / 2.0`. The program prints `6.0`.', 'Ajoute un cas `Triangle(base: Float, height: Float)`. Son aire vaut `base * height / 2.0`. Le programme affiche `6.0`.'),
        starter: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n        .Rect(w, h) => w * h\n    }\n}\n\nfn main {\n    print(area(Shape.Triangle(3.0, 4.0)))\n}\n',
        solution: 'enum Shape {\n    Circle(radius: Float)\n    Rect(width: Float, height: Float)\n    Triangle(base: Float, height: Float)\n}\n\nfn area(s: Shape) -> Float {\n    return match s {\n        .Circle(r) => 3.0 * r * r\n        .Rect(w, h) => w * h\n        .Triangle(b, h) => b * h / 2.0\n    }\n}\n\nfn main {\n    print(area(Shape.Triangle(3.0, 4.0)))\n}\n',
        expect: '6.0',
        checks: [[['Shape.Triangle(3.0, 4.0)', 'Shape.Triangle(5.0, 2.0)']]],
        hints: [
          T('Two places to change: the `enum` and the `match`.', 'Deux endroits à changer : l’`enum` et le `match`.'),
          T('In the `match`, the new case names the values it holds, like the other cases do.', 'Dans le `match`, le nouveau cas nomme les valeurs qu’il contient, comme les autres cas.'),
        ],
      },
      {
        id: 'optional',
        title: T('Maybe nothing: T?', 'Peut-être rien : T?'),
        text: {
          en: [
            'Some answers do not exist. `"12".to_int` turns a text into a number, but `"abc".to_int` has no number to give. Kova writes the type of such an answer `Int?`: “an `Int`, or nothing”. Nothing is written `none`.',
            { code: 'fn main {\n    let a: Int? := "12".to_int\n    let b: Int? := "x".to_int\n    print(a)\n    print(b)\n}', run: true },
            'You cannot compute with an `Int?`, since it may be nothing. `l.first` is the first element of a list, and an empty list has none: it is an `Int?` too. The compiler refuses the calculation, so a missing value never crashes the program:',
            { code: 'fn main {\n    let l: List<Int> := [8, 5]\n    print(l.first * 10)\n}', run: true },
            'To reach the number, look inside with `match`. It has two cases. `none =>` runs when there is nothing. A **name** that you choose (here `n`) runs when there is a value, and inside that case the name is the number itself, a plain `Int`: you can compute with it. You do not write its type: `l.first` is an `Int?`, so `n` is an `Int`.',
            { code: 'fn main {\n    let l: List<Int> := [8, 5]\n    match l.first {\n        none => print("empty list")\n        n => print("ten times the first: {n * 10}")\n    }\n}', run: true },
            'That name is a new variable, so it cannot be one that already exists. And `_` means “whatever”: it keeps nothing, so you could not use the value.',
            '`to_int` works the same way: `match some_text.to_int` asks “is this text a number?”. `none` means no. A name means yes, and holds the number. The text itself stays a text.',
          ],
          fr: [
            'Certaines réponses n’existent pas. `"12".to_int` transforme un texte en nombre, mais `"abc".to_int` n’a pas de nombre à donner. Kova écrit le type d’une telle réponse `Int?` : « un `Int`, ou rien ». Rien s’écrit `none`.',
            { code: 'fn main {\n    let a: Int? := "12".to_int\n    let b: Int? := "x".to_int\n    print(a)\n    print(b)\n}', run: true },
            'On ne peut pas calculer avec un `Int?`, puisqu’il peut ne rien contenir. `l.first` est le premier élément d’une liste, et une liste vide n’en a pas : c’est aussi un `Int?`. Le compilateur refuse le calcul, donc une valeur absente ne fait jamais planter le programme :',
            { code: 'fn main {\n    let l: List<Int> := [8, 5]\n    print(l.first * 10)\n}', run: true },
            'Pour atteindre le nombre, regarde à l’intérieur avec `match`. Il a deux cas. `none =>` s’exécute quand il n’y a rien. Un **nom** que tu choisis (ici `n`) s’exécute quand il y a une valeur, et dans ce cas le nom est le nombre lui-même, un simple `Int` : tu peux calculer avec. Tu n’écris pas son type : `l.first` est un `Int?`, donc `n` est un `Int`.',
            { code: 'fn main {\n    let l: List<Int> := [8, 5]\n    match l.first {\n        none => print("empty list")\n        n => print("ten times the first: {n * 10}")\n    }\n}', run: true },
            'Ce nom est une nouvelle variable, donc ce ne peut pas être un nom qui existe déjà. Et `_` veut dire « peu importe » : il ne garde rien, tu ne pourrais donc pas utiliser la valeur.',
            '`to_int` marche pareil : `match un_texte.to_int` pose la question « ce texte est-il un nombre ? ». `none` veut dire non. Un nom veut dire oui, et contient le nombre. Le texte lui-même reste un texte.',
          ],
        },
        task: T('`a` and `b` are texts. For each one, print its double when it is a number, and `?` when it is not. Expected: `84` then `?`.', '`a` et `b` sont des textes. Pour chacun, affiche son double si c’est un nombre, et `?` sinon. Attendu : `84` puis `?`.'),
        starter: 'fn main {\n    let a: String := "42"\n    let b: String := "kova"\n    \n}\n',
        solution: 'fn main {\n    let a: String := "42"\n    let b: String := "kova"\n    match a.to_int {\n        none => print("?")\n        n => print(n * 2)\n    }\n    match b.to_int {\n        none => print("?")\n        n => print(n * 2)\n    }\n}\n',
        expect: '84\n?',
        checks: [[['"42"', '"7"']], [['"kova"', '"9"']]],
        hints: [
          T('`a` is a text: it is `a.to_int` that may be missing, so the `match` goes on `a.to_int`, not on `a`. Then do the same for `b`.', '`a` est un texte : c’est `a.to_int` qui peut manquer, donc le `match` se fait sur `a.to_int`, pas sur `a`. Puis fais pareil pour `b`.'),
          T('Two cases: `none` when the text is not a number, and a name for the number otherwise. Write `n =>` (not `_ =>`, which throws the number away) and double `n`, not `a`.', 'Deux cas : `none` quand le texte n’est pas un nombre, et un nom pour le nombre sinon. Écris `n =>` (pas `_ =>`, qui jette le nombre) et double `n`, pas `a`.'),
        ],
      },
      {
        id: 'optional-loop',
        title: T('Optionals in a loop', 'Les optionnels dans une boucle'),
        text: {
          en: [
            'A `match` is a statement like any other: inside a `for`, the loop runs it once per element, so every element is handled on its own.',
            { code: 'fn main {\n    let rows: List<List<Int>> := [[8, 3], [], [5]]\n    for row in rows {\n        match row.first {\n            none => print("empty row")\n            n => print("starts with {n}")\n        }\n    }\n}', run: true },
            '`if n := l.first { … }` is a short form of the same `match`: the block runs only when there is a value, named `n`, and an `else` takes care of the empty case. The `else` is optional: without it, nothing happens when there is nothing.',
            { code: 'fn main {\n    let l: List<Int> := []\n    if n := l.first {\n        print("first is {n}")\n    } else {\n        print("empty list")\n    }\n}', run: true },
          ],
          fr: [
            'Un `match` est une instruction comme les autres : dans un `for`, la boucle l’exécute une fois par élément, et chaque élément est traité à part.',
            { code: 'fn main {\n    let rows: List<List<Int>> := [[8, 3], [], [5]]\n    for row in rows {\n        match row.first {\n            none => print("empty row")\n            n => print("starts with {n}")\n        }\n    }\n}', run: true },
            '`if n := l.first { … }` est une forme courte du même `match` : le bloc ne s’exécute que s’il y a une valeur, nommée `n`, et un `else` traite le cas vide. Le `else` est facultatif : sans lui, il ne se passe rien quand il n’y a rien.',
            { code: 'fn main {\n    let l: List<Int> := []\n    if n := l.first {\n        print("first is {n}")\n    } else {\n        print("empty list")\n    }\n}', run: true },
          ],
        },
        task: T('`texts` holds `"4"`, `"x"` and `"6"`. Add up the texts that are numbers and ignore the others. The program prints `10`.', '`texts` contient `"4"`, `"x"` et `"6"`. Additionne les textes qui sont des nombres et ignore les autres. Le programme affiche `10`.'),
        starter: 'fn main {\n    let texts: List<String> := ["4", "x", "6"]\n    var total: Int := 0\n    \n    print(total)\n}\n',
        solution: 'fn main {\n    let texts: List<String> := ["4", "x", "6"]\n    var total: Int := 0\n    for s in texts {\n        if n := s.to_int {\n            total += n\n        }\n    }\n    print(total)\n}\n',
        expect: '10',
        checks: [[['["4", "x", "6"]', '["1", "2"]']], [['["4", "x", "6"]', '["a"]']]],
        hints: [
          T('Go through `texts` with a `for`, and `total += …` adds to the total.', 'Parcours `texts` avec un `for`, et `total += …` ajoute au total.'),
          T('When a text is not a number there is nothing to add: `if n := s.to_int { … }` runs only when there is a number, and needs no `else`.', 'Quand un texte n’est pas un nombre, il n’y a rien à ajouter : `if n := s.to_int { … }` ne s’exécute que s’il y a un nombre, et n’a pas besoin de `else`.'),
        ],
      },
      {
        id: 'result',
        title: T('When it can fail: T or E', 'Quand ça peut échouer : T or E'),
        text: {
          en: [
            'A function that can fail says so in its type: `Int or String` is “an `Int` when it works, a `String` (the reason) when it fails”. `ok(value)` and `err(reason)` build the two cases, and `match` reads them. Nothing is hidden: no surprise exception.',
            { code: 'fn half(n: Int) -> Int or String {\n    if n % 2 != 0 {\n        return err("{n} is odd")\n    }\n    return ok(n / 2)\n}' },
          ],
          fr: [
            'Une fonction qui peut échouer le dit dans son type : `Int or String` signifie « un `Int` si ça marche, un `String` (la raison) si ça échoue ». `ok(valeur)` et `err(raison)` fabriquent les deux cas, et `match` les lit. Rien n’est caché : pas d’exception surprise.',
            { code: 'fn half(n: Int) -> Int or String {\n    if n % 2 != 0 {\n        return err("{n} is odd")\n    }\n    return ok(n / 2)\n}' },
          ],
        },
        task: T('Write `safe_divide(a, b)` that returns `err("cannot divide by zero")` when `b` is 0, and `ok(a / b)` otherwise. Expected: `5` then `cannot divide by zero`.', 'Écris `safe_divide(a, b)` qui rend `err("division par zéro impossible")` quand `b` vaut 0, et `ok(a / b)` sinon. Attendu : `5` puis `division par zéro impossible`.'),
        starter: 'fn safe_divide(a: Int, b: Int) -> Int or String {\n    return ok(0)\n}\n\nfn show(r: Int or String) {\n    match r {\n        ok(v) => print(v)\n        err(why) => print(why)\n    }\n}\n\nfn main {\n    show(safe_divide(10, 2))\n    show(safe_divide(1, 0))\n}\n',
        solution: T('fn safe_divide(a: Int, b: Int) -> Int or String {\n    if b = 0 {\n        return err("cannot divide by zero")\n    }\n    return ok(a / b)\n}\n\nfn show(r: Int or String) {\n    match r {\n        ok(v) => print(v)\n        err(why) => print(why)\n    }\n}\n\nfn main {\n    show(safe_divide(10, 2))\n    show(safe_divide(1, 0))\n}\n', 'fn safe_divide(a: Int, b: Int) -> Int or String {\n    if b = 0 {\n        return err("division par zéro impossible")\n    }\n    return ok(a / b)\n}\n\nfn show(r: Int or String) {\n    match r {\n        ok(v) => print(v)\n        err(why) => print(why)\n    }\n}\n\nfn main {\n    show(safe_divide(10, 2))\n    show(safe_divide(1, 0))\n}\n'),
        expect: T('5\ncannot divide by zero', '5\ndivision par zéro impossible'),
        checks: [[['safe_divide(10, 2)', 'safe_divide(9, 3)']]],
        hints: [
          T('Test the bad case first, and leave the function at once with `return err(…)`.', 'Teste d’abord le mauvais cas, et quitte la fonction tout de suite avec `return err(…)`.'),
          T('The good case is wrapped in `ok(…)`.', 'Le bon cas s’enveloppe dans `ok(…)`.'),
        ],
      },
    ],
  },
  {
    id: 'ownership',
    title: T('Ownership', 'La possession'),
    blurb: T('How Kova manages memory without a garbage collector, in one idea.', 'Comment Kova gère la mémoire sans ramasse-miettes, en une idée.'),
    lessons: [
      {
        id: 'var-params',
        title: T('Lending a value to change it', 'Prêter une valeur pour la modifier'),
        text: {
          en: [
            'By default a function only **reads** what it receives: it borrows the value, and gives it back untouched. To let a function change something, say so at both ends: the parameter is `var`, and the call writes `var` too. You always see, at the call, what may be changed.',
            { code: 'fn double_all(l: var List<Int>) {\n    for x in var l {\n        x := x * 2\n    }\n}\n\nfn main {\n    var l: List<Int> := [1, 2, 3]\n    double_all(var l)\n    print(l)\n}' },
            'That is the whole idea: borrowing never leaves its block, so Kova needs no garbage collector, and you never write a lifetime. `move` is the other marker: it gives the value away for good.',
          ],
          fr: [
            'Par défaut, une fonction ne fait que **lire** ce qu’elle reçoit : elle emprunte la valeur et la rend intacte. Pour qu’une fonction puisse modifier quelque chose, on le dit aux deux bouts : le paramètre est `var`, et l’appel écrit `var` aussi. On voit toujours, à l’appel, ce qui peut changer.',
            { code: 'fn double_all(l: var List<Int>) {\n    for x in var l {\n        x := x * 2\n    }\n}\n\nfn main {\n    var l: List<Int> := [1, 2, 3]\n    double_all(var l)\n    print(l)\n}' },
            'C’est toute l’idée : un emprunt ne quitte jamais son bloc, donc Kova n’a pas besoin de ramasse-miettes, et tu n’écris jamais de durée de vie. `move` est l’autre marqueur : il donne la valeur pour de bon.',
          ],
        },
        task: T('Write `fn add_one(l: var List<Int>)` that adds the number 1 at the end of the list. The program prints `[5, 1]`.', 'Écris `fn add_one(l: var List<Int>)` qui ajoute le nombre 1 à la fin de la liste. Le programme affiche `[5, 1]`.'),
        starter: T('// Write add_one here, above main\n\nfn main {\n    var l: List<Int> := [5]\n    add_one(var l)\n    print(l)\n}\n', '// Écris add_one ici, au-dessus de main\n\nfn main {\n    var l: List<Int> := [5]\n    add_one(var l)\n    print(l)\n}\n'),
        solution: 'fn add_one(l: var List<Int>) {\n    l.add(1)\n}\n\nfn main {\n    var l: List<Int> := [5]\n    add_one(var l)\n    print(l)\n}\n',
        expect: '[5, 1]',
        checks: [[['List<Int> := [5]', 'List<Int> := [8, 9]']]],
        hints: [
          T('The function takes the list with `var` after the colon, so that it may change it.', 'La fonction prend la liste avec `var` après les deux-points, pour pouvoir la modifier.'),
          T('Inside, call the list method that adds a value.', 'Dedans, appelle la méthode de liste qui ajoute une valeur.'),
        ],
      },
    ],
  },
];

// The course order: errors come after the types they use; the rest after ownership.
const at = (id) => base.findIndex((c) => c.id === id);
const [typesAt, ownAt] = [at('types'), at('ownership')];
export const chapters = [
  ...base.slice(0, typesAt + 1),
  moreChapters.errors,
  ...base.slice(typesAt + 1, ownAt + 1),
  moreChapters.files,
  moreChapters.sharing,
  moreChapters.trust,
  moreChapters.toolbox,
  ...base.slice(ownAt + 1),
];

export const flat = chapters.flatMap((c) => c.lessons.map((l) => ({ ...l, chapter: c.id })));
