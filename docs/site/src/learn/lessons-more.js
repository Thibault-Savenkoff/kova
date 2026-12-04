// The second half of the course: errors, files and the keyboard, sharing code, contracts, tools.
// Written like lessons.js (see its header). Code is written with `K`, a raw template: a `\n` inside a
// Kova text stays a `\n`. Programs that read files, the keyboard or other files get a `world` (the
// browser has none of those): files that exist, the lines the keyboard gives (see src/vfs.rs).

const T = (en, fr) => ({ en, fr });
const K = String.raw;

export const moreChapters = {
  // ---------------------------------------------------------------- after "types"
  errors: {
    id: 'errors',
    title: T('Errors without surprises', 'Des erreurs sans surprise'),
    blurb: T('Pass an error on, give nothing back, or fall back on a value: three ways to live with failure.', 'Passer une erreur, ne rien rendre, ou se rabattre sur une valeur : trois façons de vivre avec l’échec.'),
    lessons: [
      {
        id: 'question',
        title: T('Passing the error on: ?', 'Passer l’erreur : ?'),
        text: {
          en: [
            'A function that meets an error often cannot do anything about it, except tell its own caller. Writing a `match` after every call would bury the real work. `?` after a call does it in one character: if the call failed, the function **returns that error at once**; if it worked, `?` gives the value, a plain `Int` here.',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} is odd")
    }
    return ok(n / 2)
}

fn quarter(n: Int) -> Int or String {
    let h: Int := half(n)?
    return half(h)
}

fn main {
    print(quarter(12))
    print(quarter(6))
}`, run: true },
            '`quarter(12)`: 12 halves to 6, then 6 halves to 3, so we get `ok(3)`. `quarter(6)`: 6 halves to 3, and 3 is odd: the second `half` fails, and its error is the answer. And if the **first** `half` fails, `?` leaves `quarter` right there: the second line never runs.',
            'Nothing is hidden: every place where a function may stop early carries a `?`. There is no exception that can fly out of any line. The function must say so in its type: `quarter` returns `Int or String` because it can pass on a `String` error. A function that returns nothing cannot use `?`, and the compiler says why:',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} is odd")
    }
    return ok(n / 2)
}

fn show {
    let h: Int := half(4)?
    print(h)
}

fn main {
    show
}`, run: true },
            'In `main` there is nobody to give the error to: there, `?` stops the program and prints the error.',
          ],
          fr: [
            'Une fonction qui rencontre une erreur ne peut souvent rien en faire, sauf prévenir son propre appelant. Écrire un `match` après chaque appel noierait le vrai travail. `?` après un appel le fait en un caractère : si l’appel a échoué, la fonction **rend cette erreur tout de suite** ; s’il a marché, `?` donne la valeur, un simple `Int` ici.',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} est impair")
    }
    return ok(n / 2)
}

fn quarter(n: Int) -> Int or String {
    let h: Int := half(n)?
    return half(h)
}

fn main {
    print(quarter(12))
    print(quarter(6))
}`, run: true },
            '`quarter(12)` : 12 devient 6, puis 6 devient 3, on obtient `ok(3)`. `quarter(6)` : 6 devient 3, et 3 est impair : le second `half` échoue, et son erreur est la réponse. Et si le **premier** `half` échoue, `?` quitte `quarter` à cet endroit : la deuxième ligne ne s’exécute jamais.',
            'Rien n’est caché : chaque endroit où une fonction peut s’arrêter plus tôt porte un `?`. Aucune exception ne peut s’échapper de n’importe quelle ligne. La fonction doit le dire dans son type : `quarter` rend `Int or String` parce qu’elle peut transmettre une erreur `String`. Une fonction qui ne rend rien ne peut pas utiliser `?`, et le compilateur dit pourquoi :',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} est impair")
    }
    return ok(n / 2)
}

fn show {
    let h: Int := half(4)?
    print(h)
}

fn main {
    show
}`, run: true },
            'Dans `main`, personne ne peut recevoir l’erreur : là, `?` arrête le programme et affiche l’erreur.',
          ],
        },
        task: T('`half` is written. Write `eighth(n)`, which halves `n` three times, passing any error on with `?`. Expected: `ok(2)` for 16, then the error of the odd number 3 for 12.', '`half` est écrite. Écris `eighth(n)`, qui divise `n` par deux trois fois, en transmettant toute erreur avec `?`. Attendu : `ok(2)` pour 16, puis l’erreur du nombre impair 3 pour 12.'),
        starter: T(
          K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} is odd")
    }
    return ok(n / 2)
}

fn eighth(n: Int) -> Int or String {
    return ok(0)
}

fn main {
    print(eighth(16))
    print(eighth(12))
}
`,
          K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} est impair")
    }
    return ok(n / 2)
}

fn eighth(n: Int) -> Int or String {
    return ok(0)
}

fn main {
    print(eighth(16))
    print(eighth(12))
}
`),
        solution: T(
          K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} is odd")
    }
    return ok(n / 2)
}

fn eighth(n: Int) -> Int or String {
    let a: Int := half(n)?
    let b: Int := half(a)?
    return half(b)
}

fn main {
    print(eighth(16))
    print(eighth(12))
}
`,
          K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} est impair")
    }
    return ok(n / 2)
}

fn eighth(n: Int) -> Int or String {
    let a: Int := half(n)?
    let b: Int := half(a)?
    return half(b)
}

fn main {
    print(eighth(16))
    print(eighth(12))
}
`),
        expect: T('ok(2)\nerr("3 is odd")', 'ok(2)\nerr("3 est impair")'),
        checks: [[['eighth(16)', 'eighth(32)']], [['eighth(12)', 'eighth(20)']]],
        needs: [{ re: '\\?', say: T('Pass the error on with `?` after a call.', 'Transmets l’erreur avec `?` après un appel.') }],
        hints: [
          T('`?` goes right after a call that can fail: `half(n)?` is the halved number itself, or `eighth` leaves with the error.', '`?` se place juste après un appel qui peut échouer : `half(n)?` est le nombre divisé lui-même, ou `eighth` quitte avec l’erreur.'),
          T('Keep the first two results in `let` variables (each ending with `?`). The third call can be returned as it is: its result already has the right type.', 'Garde les deux premiers résultats dans des variables `let` (chacun terminé par `?`). Le troisième appel peut être rendu tel quel : son résultat a déjà le bon type.'),
        ],
      },
      {
        id: 'nothing',
        title: T('Nothing to give back: Nothing or E', 'Rien à rendre : Nothing or E'),
        text: {
          en: [
            'Some operations give nothing when they work: they check, save or send. They can still fail. Their result is `Nothing or E`: “nothing, or an error `E`”. On success they write a bare `ok`.',
            { code: K`fn validate(age: Int) -> Nothing or String {
    if age < 0 {
        return err("an age is never negative")
    }
    return ok
}

fn main {
    match validate(-3) {
        ok => print("fine")
        err(why) => print(why)
    }
}`, run: true },
            'Such a result is never lost silently. Call `validate(3)` on its own line and the compiler refuses, because a failure would go unseen:',
            { code: K`fn validate(age: Int) -> Nothing or String {
    if age < 0 {
        return err("an age is never negative")
    }
    return ok
}

fn main {
    validate(3)
}`, run: true },
            'Two ways out, as the help says. `match` it, or write `?` after the call: inside a function that itself returns `Nothing or String`, that passes the failure on, and the next line runs only when the call worked.',
            { code: K`fn in_stock(n: Int) -> Nothing or String {
    if n > 5 {
        return err("only 5 left")
    }
    return ok
}

fn order(n: Int) -> Nothing or String {
    in_stock(n)?
    print("order for {n} sent")
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("done")
        err(why) => print(why)
    }
}

fn main {
    show(order(2))
    show(order(9))
}`, run: true },
            '`order(2)`: the check works, so `?` does nothing and the next line runs. `order(9)`: the check fails, so `?` leaves `order` at once with that error: nothing is sent. There is no value to keep, so the call stands alone on its line, and no `if` is needed: `?` is the test. (This result is not an optional: it is never compared with `none`.) A function may check several things this way, one line each.',
          ],
          fr: [
            'Certaines opérations ne rendent rien quand elles marchent : elles vérifient, enregistrent, envoient. Elles peuvent quand même échouer. Leur résultat est `Nothing or E` : « rien, ou une erreur `E` ». En cas de succès, elles écrivent un simple `ok`.',
            { code: K`fn validate(age: Int) -> Nothing or String {
    if age < 0 {
        return err("un âge n’est jamais négatif")
    }
    return ok
}

fn main {
    match validate(-3) {
        ok => print("bien")
        err(why) => print(why)
    }
}`, run: true },
            'Un tel résultat ne se perd jamais en silence. Appelle `validate(3)` seul sur sa ligne et le compilateur refuse, car un échec passerait inaperçu :',
            { code: K`fn validate(age: Int) -> Nothing or String {
    if age < 0 {
        return err("un âge n’est jamais négatif")
    }
    return ok
}

fn main {
    validate(3)
}`, run: true },
            'Deux issues, comme le dit l’aide. Le `match`, ou un `?` après l’appel : dans une fonction qui rend elle-même `Nothing or String`, il transmet l’échec, et la ligne suivante ne s’exécute que si l’appel a marché.',
            { code: K`fn in_stock(n: Int) -> Nothing or String {
    if n > 5 {
        return err("il n’en reste que 5")
    }
    return ok
}

fn order(n: Int) -> Nothing or String {
    in_stock(n)?
    print("commande de {n} envoyée")
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("fait")
        err(why) => print(why)
    }
}

fn main {
    show(order(2))
    show(order(9))
}`, run: true },
            '`order(2)` : la vérification marche, `?` ne fait rien et la ligne suivante s’exécute. `order(9)` : la vérification échoue, `?` quitte `order` aussitôt avec cette erreur : rien n’est envoyé. Il n’y a aucune valeur à garder, donc l’appel reste seul sur sa ligne, et aucun `if` n’est nécessaire : `?` fait le test. (Ce résultat n’est pas un optionnel : on ne le compare jamais à `none`.) Une fonction peut vérifier plusieurs choses ainsi, une par ligne.',
          ],
        },
        task: T('`positive` and `even` are written. Write `validate(n)`: it passes on the first failure with `?`, and gives `ok` when both checks pass. Expected: `valid`, then `-2 is not positive`, then `3 is not even`.', '`positive` et `even` sont écrites. Écris `validate(n)` : elle transmet le premier échec avec `?`, et rend `ok` quand les deux vérifications passent. Attendu : `valide`, puis `-2 n’est pas positif`, puis `3 n’est pas pair`.'),
        starter: T(
          K`fn positive(n: Int) -> Nothing or String {
    if n <= 0 {
        return err("{n} is not positive")
    }
    return ok
}

fn even(n: Int) -> Nothing or String {
    if n % 2 != 0 {
        return err("{n} is not even")
    }
    return ok
}

fn validate(n: Int) -> Nothing or String {
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("valid")
        err(why) => print(why)
    }
}

fn main {
    show(validate(4))
    show(validate(-2))
    show(validate(3))
}
`,
          K`fn positive(n: Int) -> Nothing or String {
    if n <= 0 {
        return err("{n} n’est pas positif")
    }
    return ok
}

fn even(n: Int) -> Nothing or String {
    if n % 2 != 0 {
        return err("{n} n’est pas pair")
    }
    return ok
}

fn validate(n: Int) -> Nothing or String {
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("valide")
        err(why) => print(why)
    }
}

fn main {
    show(validate(4))
    show(validate(-2))
    show(validate(3))
}
`),
        solution: T(
          K`fn positive(n: Int) -> Nothing or String {
    if n <= 0 {
        return err("{n} is not positive")
    }
    return ok
}

fn even(n: Int) -> Nothing or String {
    if n % 2 != 0 {
        return err("{n} is not even")
    }
    return ok
}

fn validate(n: Int) -> Nothing or String {
    positive(n)?
    even(n)?
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("valid")
        err(why) => print(why)
    }
}

fn main {
    show(validate(4))
    show(validate(-2))
    show(validate(3))
}
`,
          K`fn positive(n: Int) -> Nothing or String {
    if n <= 0 {
        return err("{n} n’est pas positif")
    }
    return ok
}

fn even(n: Int) -> Nothing or String {
    if n % 2 != 0 {
        return err("{n} n’est pas pair")
    }
    return ok
}

fn validate(n: Int) -> Nothing or String {
    positive(n)?
    even(n)?
    return ok
}

fn show(r: Nothing or String) {
    match r {
        ok => print("valide")
        err(why) => print(why)
    }
}

fn main {
    show(validate(4))
    show(validate(-2))
    show(validate(3))
}
`),
        expect: T('valid\n-2 is not positive\n3 is not even', 'valide\n-2 n’est pas positif\n3 n’est pas pair'),
        checks: [[['validate(4)', 'validate(7)']], [['validate(-2)', 'validate(-8)']]],
        needs: [{ re: '\\?', say: T('Pass the failures on with `?`.', 'Transmets les échecs avec `?`.') }],
        hints: [
          T('Inside `validate`, call `positive(n)` and `even(n)` on their own lines, each followed by `?`.', 'Dans `validate`, appelle `positive(n)` et `even(n)` chacune sur sa ligne, suivie de `?`.'),
          T('When both lines pass, the function ends with a bare `return ok`.', 'Quand les deux lignes passent, la fonction finit par un simple `return ok`.'),
        ],
      },
      {
        id: 'fallback',
        title: T('A value when it fails: else', 'Une valeur de secours : else'),
        text: {
          en: [
            'Sometimes a missing value or an error is no problem: you just want a default. `else` after an optional or a result gives the value inside, or the one on its right when there is none.',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} is odd")
    }
    return ok(n / 2)
}

fn main {
    print("12".to_int else 0)
    print("x".to_int else 0)
    print(half(8) else -1)
    print(half(7) else -1)
}`, run: true },
            'It reads as “this, or else that”, and the right side is only worked out when needed. The result is a plain value, not an optional: you can add to it straight away.',
            'When there is no good default, `else` can **leave** instead: `else return value`, `else break`, `else continue`. After the line, the variable is a plain value, since the failure case has already gone.',
            { code: K`fn double(word: String) -> Int {
    let n: Int := word.to_int else {
        print("not a number: {word}")
        return 0
    }
    return n * 2
}

fn main {
    print(double("21"))
    print(double("x"))
}`, run: true },
            'A block after `else` must end by leaving, otherwise `n` would have no value on that path.',
            'Which one? If you have a value to use instead, write it right after `else`: one line, no block. Leave only when there is none. And remember that `return` leaves the **whole function**, even from inside a loop; it gives a result back, it is not needed to change a variable.',
          ],
          fr: [
            'Parfois une valeur absente ou une erreur n’est pas un problème : on veut juste une valeur par défaut. `else` après un optionnel ou un résultat donne la valeur qu’il contient, ou celle de droite quand il n’y en a pas.',
            { code: K`fn half(n: Int) -> Int or String {
    if n % 2 != 0 {
        return err("{n} est impair")
    }
    return ok(n / 2)
}

fn main {
    print("12".to_int else 0)
    print("x".to_int else 0)
    print(half(8) else -1)
    print(half(7) else -1)
}`, run: true },
            'Cela se lit « ceci, sinon cela », et la partie de droite n’est calculée que si besoin. Le résultat est une valeur ordinaire, pas un optionnel : tu peux lui ajouter quelque chose tout de suite.',
            'Quand il n’y a pas de bonne valeur par défaut, `else` peut **quitter** à la place : `else return valeur`, `else break`, `else continue`. Après la ligne, la variable est une valeur ordinaire, puisque le cas d’échec est déjà parti.',
            { code: K`fn double(word: String) -> Int {
    let n: Int := word.to_int else {
        print("pas un nombre : {word}")
        return 0
    }
    return n * 2
}

fn main {
    print(double("21"))
    print(double("x"))
}`, run: true },
            'Un bloc après `else` doit finir par quitter, sinon `n` n’aurait pas de valeur sur ce chemin.',
            'Laquelle choisir ? Si tu as une valeur à utiliser à la place, écris-la juste après `else` : une ligne, sans bloc. Ne quitte que s’il n’y en a pas. Et retiens que `return` quitte **toute la fonction**, même depuis une boucle ; il rend un résultat, on n’en a pas besoin pour modifier une variable.',
          ],
        },
        task: T('Add up the numbers in `words`; a text that is not a number counts as 0. Expected: `14`.', 'Additionne les nombres de `words` ; un texte qui n’est pas un nombre compte pour 0. Attendu : `14`.'),
        starter: T(K`fn main {
    let words: List<String> := ["4", "x", "10"]
    var total: Int := 0
    for w in words {
        // add each number to total
    }
    print(total)
}
`, K`fn main {
    let words: List<String> := ["4", "x", "10"]
    var total: Int := 0
    for w in words {
        // ajoute chaque nombre à total
    }
    print(total)
}
`),
        solution: K`fn main {
    let words: List<String> := ["4", "x", "10"]
    var total: Int := 0
    for w in words {
        total += w.to_int else 0
    }
    print(total)
}
`,
        expect: '14',
        checks: [[['["4", "x", "10"]', '["1", "2", "y"]']], [['["4", "x", "10"]', '["x", "x", "9"]']]],
        needs: [{ re: 'else', say: T('Use `else` to give a default to a text that is not a number.', 'Utilise `else` pour donner une valeur par défaut à un texte qui n’est pas un nombre.') }],
        hints: [
          T('`w.to_int` is an `Int?`: a number, or nothing. `else 0` turns the nothing into 0.', '`w.to_int` est un `Int?` : un nombre, ou rien. `else 0` transforme le rien en 0.'),
          T('Then add the result to `total` with `+=`, one line in the loop.', 'Ensuite ajoute le résultat à `total` avec `+=`, une seule ligne dans la boucle.'),
        ],
      },
    ],
  },

  // ---------------------------------------------------------------- after "ownership"
  files: {
    id: 'files',
    title: T('Files and the keyboard', 'Fichiers et clavier'),
    blurb: T('Read and write files, and read what the user types. Here the files and the keyboard are pretend, so you can practise anywhere.', 'Lire et écrire des fichiers, et lire ce que tape l’utilisateur. Ici les fichiers et le clavier sont simulés, pour s’entraîner n’importe où.'),
    lessons: [
      {
        id: 'files-read',
        title: T('Reading a file', 'Lire un fichier'),
        world: T(
          { files: { 'notes.txt': 'Buy milk\nCall Ada\nRead a book\n' } },
          { files: { 'notes.txt': 'Acheter du lait\nAppeler Ada\nLire un livre\n' } },
        ),
        text: {
          en: [
            'Files are in the `files` module: `import files` at the top of the program. Reading can fail, since the file may not exist, so `files.read(path)` returns a `String or files.IoError`. You already know what to do with such a result.',
            'In this course, nothing is read from your computer: the lesson invents a few files and keeps them in memory, so the same programs work on every machine. Here, `notes.txt` exists and `missing.txt` does not.',
            { code: K`import files

fn main {
    match files.read("notes.txt") {
        ok(text) => print(text)
        err(e) => print("cannot read: {e}")
    }
    match files.read("missing.txt") {
        ok(text) => print(text)
        err(e) => print("cannot read: {e}")
    }
}`, run: true, world: T({ files: { 'notes.txt': 'Buy milk\nCall Ada\nRead a book\n' } }, { files: { 'notes.txt': 'Acheter du lait\nAppeler Ada\nLire un livre\n' } }) },
            'The error says what went wrong: `NotFound` for a file that is not there, `Denied` when you may not open it, and a few more.',
            'In a small program, `?` after the call stops the program with that error, so the happy path stays short. `files.lines(path)` gives the lines as a list of texts, without their end of line.',
            { code: K`import files

fn main {
    let lines: List<String> := files.lines("notes.txt")?
    print(lines.length)
    print(lines[0])
}`, run: true, world: T({ files: { 'notes.txt': 'Buy milk\nCall Ada\nRead a book\n' } }, { files: { 'notes.txt': 'Acheter du lait\nAppeler Ada\nLire un livre\n' } }) },
          ],
          fr: [
            'Les fichiers sont dans le module `files` : `import files` en haut du programme. Lire peut échouer, puisque le fichier peut ne pas exister, donc `files.read(chemin)` rend un `String or files.IoError`. Tu sais déjà quoi faire d’un tel résultat.',
            'Dans ce cours, rien n’est lu sur ton ordinateur : la leçon invente quelques fichiers et les garde en mémoire, pour que les mêmes programmes marchent sur toutes les machines. Ici, `notes.txt` existe et `missing.txt` n’existe pas.',
            { code: K`import files

fn main {
    match files.read("notes.txt") {
        ok(text) => print(text)
        err(e) => print("lecture impossible : {e}")
    }
    match files.read("missing.txt") {
        ok(text) => print(text)
        err(e) => print("lecture impossible : {e}")
    }
}`, run: true, world: T({ files: { 'notes.txt': 'Buy milk\nCall Ada\nRead a book\n' } }, { files: { 'notes.txt': 'Acheter du lait\nAppeler Ada\nLire un livre\n' } }) },
            'L’erreur dit ce qui s’est passé : `NotFound` pour un fichier absent, `Denied` quand tu n’as pas le droit de l’ouvrir, et quelques autres.',
            'Dans un petit programme, `?` après l’appel arrête le programme avec cette erreur, et le chemin heureux reste court. `files.lines(chemin)` donne les lignes sous forme de liste de textes, sans leur fin de ligne.',
            { code: K`import files

fn main {
    let lines: List<String> := files.lines("notes.txt")?
    print(lines.length)
    print(lines[0])
}`, run: true, world: T({ files: { 'notes.txt': 'Buy milk\nCall Ada\nRead a book\n' } }, { files: { 'notes.txt': 'Acheter du lait\nAppeler Ada\nLire un livre\n' } }) },
          ],
        },
        task: T('Print how many lines `notes.txt` has. Then try to read `todo.txt`: print its text if it exists, and `no todo list` if it cannot be read. Expected: `3`, then `no todo list`.', 'Affiche le nombre de lignes de `notes.txt`. Puis essaie de lire `todo.txt` : affiche son texte s’il existe, et `pas de liste` s’il ne peut pas être lu. Attendu : `3`, puis `pas de liste`.'),
        starter: T(K`import files

fn main {
    // count the lines of notes.txt, then try todo.txt
}
`, K`import files

fn main {
    // compte les lignes de notes.txt, puis essaie todo.txt
}
`),
        solution: T(
          K`import files

fn main {
    let lines: List<String> := files.lines("notes.txt")?
    print(lines.length)
    match files.read("todo.txt") {
        ok(text) => print(text)
        err(_) => print("no todo list")
    }
}
`,
          K`import files

fn main {
    let lines: List<String> := files.lines("notes.txt")?
    print(lines.length)
    match files.read("todo.txt") {
        ok(text) => print(text)
        err(_) => print("pas de liste")
    }
}
`),
        expect: T('3\nno todo list', '3\npas de liste'),
        checks: [[['"todo.txt"', '"notes.txt"']]],
        needs: [{ re: 'files\\.lines|files\\.read', say: T('Read the files with the `files` module.', 'Lis les fichiers avec le module `files`.') }],
        hints: [
          T('`files.lines("notes.txt")?` is the list of lines; its `length` is the count.', '`files.lines("notes.txt")?` est la liste des lignes ; sa `length` est le nombre.'),
          T('For `todo.txt`, `match` the result of `files.read`: `ok(text)` prints the text, `err(_)` prints the message. `_` means you do not need the error itself.', 'Pour `todo.txt`, fais un `match` sur le résultat de `files.read` : `ok(text)` affiche le texte, `err(_)` affiche le message. `_` veut dire que l’erreur elle-même ne t’intéresse pas.'),
        ],
      },
      {
        id: 'files-write',
        title: T('Writing a file', 'Écrire un fichier'),
        world: { files: {} },
        text: {
          en: [
            '`files.write(path, text)` puts a text in a file, creating it or replacing what was there. `files.append(path, text)` adds at the end. Both return `Nothing or files.IoError`, so you know the rule: use `?`, or `match`, or `else`.',
            { code: K`import files

fn main {
    files.write("log.txt", "start\n")?
    files.append("log.txt", "step 1\n")?
    files.append("log.txt", "step 2\n")?
    print(files.lines("log.txt")?)
    print(files.exists("log.txt"))
    print(files.list(".")?)
}`, run: true, world: { files: {} } },
            'Other functions work on whole files and folders: `files.exists`, `files.list` (the names in a folder), `files.remove`, `files.copy(a) to(b)`, `files.make_folder`.',
            'For a task that can fail where you only want to say so, `else` takes a whole statement on the same line: it runs only on failure.',
            { code: K`import files

fn main {
    files.write("no/such/folder/a.txt", "hi") else print("cannot save")
}`, run: true, world: { files: {} } },
          ],
          fr: [
            '`files.write(chemin, texte)` met un texte dans un fichier, en le créant ou en remplaçant ce qu’il contenait. `files.append(chemin, texte)` ajoute à la fin. Les deux rendent `Nothing or files.IoError`, tu connais donc la règle : `?`, ou `match`, ou `else`.',
            { code: K`import files

fn main {
    files.write("log.txt", "début\n")?
    files.append("log.txt", "étape 1\n")?
    files.append("log.txt", "étape 2\n")?
    print(files.lines("log.txt")?)
    print(files.exists("log.txt"))
    print(files.list(".")?)
}`, run: true, world: { files: {} } },
            'D’autres fonctions travaillent sur des fichiers et dossiers entiers : `files.exists`, `files.list` (les noms dans un dossier), `files.remove`, `files.copy(a) to(b)`, `files.make_folder`.',
            'Pour une tâche qui peut échouer et dont tu veux seulement signaler l’échec, `else` accepte une instruction entière sur la même ligne : elle ne s’exécute qu’en cas d’échec.',
            { code: K`import files

fn main {
    files.write("no/such/folder/a.txt", "salut") else print("enregistrement impossible")
}`, run: true, world: { files: {} } },
          ],
        },
        task: T('Make the list of the squares of 1 to 5 as texts, write them in `squares.txt`, one per line (`lines.join("\\n")` glues a list of texts with line breaks), then read the file back by lines and print that list. Expected: `["1", "4", "9", "16", "25"]`.', 'Fabrique la liste des carrés de 1 à 5 sous forme de textes, écris-les dans `squares.txt`, un par ligne (`lines.join("\\n")` colle une liste de textes avec des retours à la ligne), puis relis le fichier ligne par ligne et affiche cette liste. Attendu : `["1", "4", "9", "16", "25"]`.'),
        starter: T(K`import files

fn main {
    var lines: List<String> := []
    // fill lines, write the file, read it back
}
`, K`import files

fn main {
    var lines: List<String> := []
    // remplis lines, écris le fichier, relis-le
}
`),
        solution: K`import files

fn main {
    var lines: List<String> := []
    for i in 1..=5 {
        lines.add("{i * i}")
    }
    files.write("squares.txt", lines.join("\n"))?
    print(files.lines("squares.txt")?)
}
`,
        expect: '["1", "4", "9", "16", "25"]',
        needs: [{ re: '\\bfor\\b|\\.map', say: T('Build the texts with a loop.', 'Fabrique les textes avec une boucle.') }, { re: '\\*|pow', say: T('Compute the squares.', 'Calcule les carrés.') }, { re: 'files\\.write', say: T('Write the file with `files.write`.', 'Écris le fichier avec `files.write`.') }, { re: 'files\\.(lines|read)', say: T('Read it back from the file.', 'Relis-le depuis le fichier.') }],
        hints: [
          T('A loop `for i in 1..=5` and `lines.add("{i * i}")` build the texts: `{ … }` inside a text computes.', 'Une boucle `for i in 1..=5` et `lines.add("{i * i}")` construisent les textes : `{ … }` dans un texte calcule.'),
          T('`files.write("squares.txt", lines.join("\\n"))?` then `print(files.lines("squares.txt")?)`.', '`files.write("squares.txt", lines.join("\\n"))?` puis `print(files.lines("squares.txt")?)`.'),
        ],
      },
      {
        id: 'keyboard',
        title: T('Reading what is typed', 'Lire ce qui est tapé'),
        world: T({ files: {}, input: 'Ada\n\nGrace\n' }, { files: {}, input: 'Ada\n\nGrace\n' }),
        text: {
          en: [
            '`read_line` waits for the user to type a line and returns it as a `String?`: the text without its end of line, or `none` when there is nothing more to read (the user closed the input). So you meet `else` again, and the best use of it: stop the loop when the input ends.',
            'In this course the keyboard is pretend too: each lesson decides what the user “types”. This one types the lines `3`, `4`, `x`, `10`.',
            { code: K`fn main {
    var total: Int := 0
    while true {
        let line: String := read_line else break
        let n: Int := line.to_int else continue
        total += n
    }
    print(total)
}`, run: true, world: { files: {}, input: '3\n4\nx\n10\n' } },
            'Read it as a story. Forever: take a line, or stop when there is none; turn it into a number, or skip it when it is not one; add it. `x` is skipped, so the total is 17.',
          ],
          fr: [
            '`read_line` attend que l’utilisateur tape une ligne et la rend sous forme de `String?` : le texte sans sa fin de ligne, ou `none` quand il n’y a plus rien à lire (l’utilisateur a fermé l’entrée). Tu retrouves donc `else`, et son meilleur usage : arrêter la boucle quand l’entrée se termine.',
            'Dans ce cours, le clavier est simulé aussi : chaque leçon décide de ce que l’utilisateur « tape ». Celle-ci tape les lignes `3`, `4`, `x`, `10`.',
            { code: K`fn main {
    var total: Int := 0
    while true {
        let line: String := read_line else break
        let n: Int := line.to_int else continue
        total += n
    }
    print(total)
}`, run: true, world: { files: {}, input: '3\n4\nx\n10\n' } },
            'Lis-le comme une histoire. Sans fin : prends une ligne, ou arrête-toi s’il n’y en a plus ; transforme-la en nombre, ou saute-la si ce n’en est pas un ; ajoute-la. `x` est sautée, donc le total est 17.',
          ],
        },
        task: T('The keyboard types `Ada`, an empty line, then `Grace`. Greet each name with `Hello, Ada!`, and ignore empty lines. Expected: `Hello, Ada!` then `Hello, Grace!`.', 'Le clavier tape `Ada`, une ligne vide, puis `Grace`. Salue chaque prénom avec `Bonjour, Ada !`, et ignore les lignes vides. Attendu : `Bonjour, Ada !` puis `Bonjour, Grace !`.'),
        starter: T(K`fn main {
    // read the lines until there are no more
}
`, K`fn main {
    // lis les lignes jusqu’à ce qu’il n’y en ait plus
}
`),
        solution: T(
          K`fn main {
    while true {
        let name: String := read_line else break
        if name != "" {
            print("Hello, {name}!")
        }
    }
}
`,
          K`fn main {
    while true {
        let name: String := read_line else break
        if name != "" {
            print("Bonjour, {name} !")
        }
    }
}
`),
        expect: T('Hello, Ada!\nHello, Grace!', 'Bonjour, Ada !\nBonjour, Grace !'),
        needs: [{ re: 'read_line', say: T('Read the names with `read_line`.', 'Lis les prénoms avec `read_line`.') }, { re: 'else', say: T('Stop the loop with `else break` when there is no more input.', 'Arrête la boucle avec `else break` quand il n’y a plus d’entrée.') }],
        hints: [
          T('`while true { … }` repeats; inside, `let name: String := read_line else break` leaves the loop when the input ends.', '`while true { … }` répète ; dedans, `let name: String := read_line else break` quitte la boucle quand l’entrée se termine.'),
          T('An empty line is a text equal to `""`: greet only when `name != ""`.', 'Une ligne vide est un texte égal à `""` : ne salue que si `name != ""`.'),
        ],
      },
    ],
  },

  sharing: {
    id: 'sharing',
    title: T('Writing code once', 'Écrire le code une fois'),
    blurb: T('What several types have in common, one function for many types, and new methods for types you did not write.', 'Ce que plusieurs types ont en commun, une fonction pour plusieurs types, et de nouvelles méthodes pour des types écrits par d’autres.'),
    lessons: [
      {
        id: 'interface',
        title: T('What types have in common: interface', 'Ce que les types ont en commun : interface'),
        text: {
          en: [
            'A `Square` and a `Rect` are different types, but both have an area. An **interface** lists methods that several types promise to have. A type follows it by naming it after `:`, and the compiler checks the promise.',
            { code: K`interface Animal {
    fn sound(self) -> String

    fn twice(self) -> String {
        return "{self.sound} {self.sound}"
    }
}

struct Dog : Animal {
    fn sound(self) -> String {
        return "woof"
    }
}

struct Cat : Animal {
    fn sound(self) -> String {
        return "meow"
    }

    fn twice(self) -> String {
        return "purr"
    }
}

fn main {
    print(Dog {}.twice)
    print(Cat {}.twice)
}`, run: true },
            'A method **without** a body (`sound`) must be written by every type that follows the interface. A method **with** a body (`twice`) is a default: a type gets it for free, or writes its own, as `Cat` does. Forgetting one is found at once, and the error names the method to write:',
            { code: K`interface Animal {
    fn sound(self) -> String
}

struct Dog : Animal {
    name: String
}

fn main {
}`, run: true },
          ],
          fr: [
            'Un `Square` et un `Rect` sont des types différents, mais tous deux ont une aire. Une **interface** liste des méthodes que plusieurs types promettent d’avoir. Un type la suit en la nommant après `:`, et le compilateur vérifie la promesse.',
            { code: K`interface Animal {
    fn sound(self) -> String

    fn twice(self) -> String {
        return "{self.sound} {self.sound}"
    }
}

struct Dog : Animal {
    fn sound(self) -> String {
        return "ouaf"
    }
}

struct Cat : Animal {
    fn sound(self) -> String {
        return "miaou"
    }

    fn twice(self) -> String {
        return "ronron"
    }
}

fn main {
    print(Dog {}.twice)
    print(Cat {}.twice)
}`, run: true },
            'Une méthode **sans** corps (`sound`) doit être écrite par chaque type qui suit l’interface. Une méthode **avec** corps (`twice`) est une valeur par défaut : le type l’obtient gratuitement, ou écrit la sienne, comme `Cat`. En oublier une se voit tout de suite, et l’erreur nomme la méthode à écrire :',
            { code: K`interface Animal {
    fn sound(self) -> String
}

struct Dog : Animal {
    name: String
}

fn main {
}`, run: true },
          ],
        },
        task: T('`Shape` and `Square` are written. Write the struct `Rect`, with the fields `width` and `height` (both `Int`), that follows `Shape`. Expected: `16`, then `10`.', '`Shape` et `Square` sont écrites. Écris la struct `Rect`, avec les champs `width` et `height` (tous deux `Int`), qui suit `Shape`. Attendu : `16`, puis `10`.'),
        starter: T(K`interface Shape {
    fn area(self) -> Int
}

struct Square : Shape {
    side: Int

    fn area(self) -> Int {
        return self.side * self.side
    }
}

// write Rect here

fn main {
    print(Square { side := 4 }.area)
    print(Rect { width := 2, height := 5 }.area)
}
`, K`interface Shape {
    fn area(self) -> Int
}

struct Square : Shape {
    side: Int

    fn area(self) -> Int {
        return self.side * self.side
    }
}

// écris Rect ici

fn main {
    print(Square { side := 4 }.area)
    print(Rect { width := 2, height := 5 }.area)
}
`),
        solution: K`interface Shape {
    fn area(self) -> Int
}

struct Square : Shape {
    side: Int

    fn area(self) -> Int {
        return self.side * self.side
    }
}

struct Rect : Shape {
    width: Int
    height: Int

    fn area(self) -> Int {
        return self.width * self.height
    }
}

fn main {
    print(Square { side := 4 }.area)
    print(Rect { width := 2, height := 5 }.area)
}
`,
        expect: '16\n10',
        checks: [[['width := 2, height := 5', 'width := 3, height := 7']]],
        needs: [{ re: 'struct\\s+Rect\\s*:\\s*Shape', say: T('`Rect` must follow `Shape`: `struct Rect : Shape`.', '`Rect` doit suivre `Shape` : `struct Rect : Shape`.') }],
        hints: [
          T('Copy the shape of `Square`: a name, `: Shape`, its fields, then the method `area`.', 'Reprends la forme de `Square` : un nom, `: Shape`, ses champs, puis la méthode `area`.'),
          T('The area of a rectangle multiplies its two fields: `self.width` and `self.height`.', 'L’aire d’un rectangle multiplie ses deux champs : `self.width` et `self.height`.'),
        ],
      },
      {
        id: 'standard',
        title: T('Comparing and showing: Comparable and Display', 'Comparer et montrer : Comparable et Display'),
        text: {
          en: [
            'Three interfaces come with the language, and each one gives a type its operators. `Equal` gives `=` and `!=` (the fields are compared one by one when you write nothing). `Comparable` needs a method `less`, and gives `<`, `<=`, `>`, `>=` and `l.sorted`. `Display` needs `to_string`, and gives the type its text in `"{…}"` and in `print`.',
            { code: K`struct Version : Comparable, Display {
    major: Int
    minor: Int

    fn less(self, other: Version) -> Bool {
        return self.major < other.major || (self.major = other.major && self.minor < other.minor)
    }

    fn to_string(self) -> String {
        return "v{self.major}.{self.minor}"
    }
}

fn main {
    let versions: List<Version> := [Version { major := 2, minor := 0 }, Version { major := 1, minor := 9 }, Version { major := 1, minor := 10 }]
    print(versions.sorted)
    print("latest: {versions.sorted[2]}")
}`, run: true },
            'Nothing is given without being asked: a struct is not comparable, nor shown in a text, until it follows the interface. That way `a < b` always means an order that someone chose.',
          ],
          fr: [
            'Trois interfaces sont fournies avec le langage, et chacune donne ses opérateurs à un type. `Equal` donne `=` et `!=` (les champs se comparent un à un quand tu n’écris rien). `Comparable` demande une méthode `less`, et donne `<`, `<=`, `>`, `>=` et `l.sorted`. `Display` demande `to_string`, et donne au type son texte dans `"{…}"` et dans `print`.',
            { code: K`struct Version : Comparable, Display {
    major: Int
    minor: Int

    fn less(self, other: Version) -> Bool {
        return self.major < other.major || (self.major = other.major && self.minor < other.minor)
    }

    fn to_string(self) -> String {
        return "v{self.major}.{self.minor}"
    }
}

fn main {
    let versions: List<Version> := [Version { major := 2, minor := 0 }, Version { major := 1, minor := 9 }, Version { major := 1, minor := 10 }]
    print(versions.sorted)
    print("dernière : {versions.sorted[2]}")
}`, run: true },
            'Rien n’est donné sans être demandé : une struct n’est pas comparable, ni montrée dans un texte, tant qu’elle ne suit pas l’interface. Ainsi `a < b` veut toujours dire un ordre que quelqu’un a choisi.',
          ],
        },
        task: T('`Score` shows itself as `30 pts`. Write its method `less` so that scores sort by `points`. Expected: `[5 pts, 20 pts, 30 pts]`.', '`Score` s’affiche comme `30 pts`. Écris sa méthode `less` pour que les scores se trient selon `points`. Attendu : `[5 pts, 20 pts, 30 pts]`.'),
        starter: K`struct Score : Comparable, Display {
    points: Int

    fn less(self, other: Score) -> Bool {
        return false
    }

    fn to_string(self) -> String {
        return "{self.points} pts"
    }
}

fn main {
    let scores: List<Score> := [Score { points := 30 }, Score { points := 5 }, Score { points := 20 }]
    print(scores.sorted)
}
`,
        solution: K`struct Score : Comparable, Display {
    points: Int

    fn less(self, other: Score) -> Bool {
        return self.points < other.points
    }

    fn to_string(self) -> String {
        return "{self.points} pts"
    }
}

fn main {
    let scores: List<Score> := [Score { points := 30 }, Score { points := 5 }, Score { points := 20 }]
    print(scores.sorted)
}
`,
        expect: '[5 pts, 20 pts, 30 pts]',
        checks: [[['points := 5', 'points := 50']]],
        hints: [
          T('`less(self, other)` answers “does `self` come before `other`?”: it returns a `Bool`.', '`less(self, other)` répond à « `self` vient-il avant `other` ? » : elle rend un `Bool`.'),
          T('Compare the two `points` with `<`.', 'Compare les deux `points` avec `<`.'),
        ],
      },
      {
        id: 'generic',
        title: T('One function for many types: generics', 'Une fonction pour plusieurs types : les génériques'),
        text: {
          en: [
            'A function that finds the larger of two numbers is the same as one for two texts. A **generic** function is written once for many types: its type parameters come between `<…>` after its name, with what they must allow. `T: Comparable` means “any type `T` that can be compared”.',
            { code: K`fn larger<T: Comparable>(a: T, b: T) -> T {
    if a < b {
        return b.clone
    }
    return a.clone
}

fn main {
    print(larger(3, 8))
    print(larger("pear", "apple"))
    print(larger(2.5, 1.0))
}`, run: true },
            'Kova works out `T` from the arguments, so you write nothing at the call. Why `.clone`? A parameter is only **borrowed** from the caller, so the function cannot give it away: it gives back a copy. Without bounds (`fn first_or<T>(…)`) the function can only move values around; with `T: Comparable` it can also compare them.',
          ],
          fr: [
            'Une fonction qui cherche le plus grand de deux nombres est la même que pour deux textes. Une fonction **générique** s’écrit une fois pour plusieurs types : ses paramètres de type se mettent entre `<…>` après son nom, avec ce qu’ils doivent permettre. `T: Comparable` veut dire « n’importe quel type `T` qui se compare ».',
            { code: K`fn larger<T: Comparable>(a: T, b: T) -> T {
    if a < b {
        return b.clone
    }
    return a.clone
}

fn main {
    print(larger(3, 8))
    print(larger("poire", "pomme"))
    print(larger(2.5, 1.0))
}`, run: true },
            'Kova trouve `T` d’après les arguments, tu n’écris donc rien à l’appel. Pourquoi `.clone` ? Un paramètre est seulement **prêté** par l’appelant, la fonction ne peut donc pas le donner : elle rend une copie. Sans borne (`fn first_or<T>(…)`), la fonction ne peut que déplacer des valeurs ; avec `T: Comparable`, elle peut aussi les comparer.',
          ],
        },
        task: T('Write the generic `first_or<T>(l, fallback)`: the first element of the list `l`, or a copy of `fallback` when the list is empty. Expected: `4`, then `none`.', 'Écris la fonction générique `first_or<T>(l, fallback)` : le premier élément de la liste `l`, ou une copie de `fallback` quand la liste est vide. Attendu : `4`, puis `none`.'),
        starter: T(K`// write first_or here

fn main {
    let empty: List<String> := []
    print(first_or([4, 5], 0))
    print(first_or(empty, "none"))
}
`, K`// écris first_or ici

fn main {
    let empty: List<String> := []
    print(first_or([4, 5], 0))
    print(first_or(empty, "none"))
}
`),
        solution: K`fn first_or<T>(l: List<T>, fallback: T) -> T {
    return l.first else fallback.clone
}

fn main {
    let empty: List<String> := []
    print(first_or([4, 5], 0))
    print(first_or(empty, "none"))
}
`,
        expect: '4\nnone',
        checks: [[['[4, 5]', '[9, 5]']], [['"none"', '"nothing"']]],
        needs: [{ re: 'first_or<\\s*T\\s*>', say: T('Write it generic: `fn first_or<T>(…)`.', 'Écris-la générique : `fn first_or<T>(…)`.') }],
        hints: [
          T('The signature: `fn first_or<T>(l: List<T>, fallback: T) -> T`.', 'La signature : `fn first_or<T>(l: List<T>, fallback: T) -> T`.'),
          T('`l.first` is an optional (`T?`): `else` gives its value, or the fallback. The fallback is borrowed, so give a copy: `fallback.clone`.', '`l.first` est un optionnel (`T?`) : `else` donne sa valeur, ou la valeur de secours. Elle est prêtée, donne donc une copie : `fallback.clone`.'),
        ],
      },
      {
        id: 'extend',
        title: T('New methods for old types: extend', 'De nouvelles méthodes pour d’anciens types : extend'),
        text: {
          en: [
            'You do not own `Int` or `String`, but you may still give them methods. `extend` adds methods to a type you did not write, whether it comes from the language, from a library or from another file. Inside, `self` is the value the method is called on.',
            { code: K`extend Int {
    fn double(self) -> Int {
        return self * 2
    }
}

fn main {
    print(4.double)
    print(21.double)
}`, run: true },
            'After that, the new method is used like any other: `4.double`. It works on `String`, `Float`, `List<Int>`, `Map<String, Int>`, and on your own structs.',
          ],
          fr: [
            '`Int` et `String` ne t’appartiennent pas, mais tu peux quand même leur donner des méthodes. `extend` ajoute des méthodes à un type que tu n’as pas écrit, qu’il vienne du langage, d’une bibliothèque ou d’un autre fichier. Dedans, `self` est la valeur sur laquelle la méthode est appelée.',
            { code: K`extend Int {
    fn double(self) -> Int {
        return self * 2
    }
}

fn main {
    print(4.double)
    print(21.double)
}`, run: true },
            'Ensuite, la nouvelle méthode s’utilise comme toute autre : `4.double`. Cela marche sur `String`, `Float`, `List<Int>`, `Map<String, Int>`, et sur tes propres structs.',
          ],
        },
        task: T('Give every `String` a method `shout`, which gives its text in capitals followed by `!` (`to_upper` makes capitals). Expected: `HELLO!`, then `KOVA!`.', 'Donne à tout `String` une méthode `shout`, qui donne son texte en majuscules suivi de `!` (`to_upper` met en majuscules). Attendu : `HELLO!`, puis `KOVA!`.'),
        starter: T(K`// write the extension here

fn main {
    print("hello".shout)
    print("kova".shout)
}
`, K`// écris l’extension ici

fn main {
    print("hello".shout)
    print("kova".shout)
}
`),
        solution: K`extend String {
    fn shout(self) -> String {
        return "{self.to_upper}!"
    }
}

fn main {
    print("hello".shout)
    print("kova".shout)
}
`,
        expect: 'HELLO!\nKOVA!',
        checks: [[['"hello"', '"bye"']]],
        needs: [{ re: 'extend\\s+String', say: T('Write `extend String { … }`.', 'Écris `extend String { … }`.') }],
        hints: [
          T('`extend String { … }` holds the method, written like any `fn` with `self` as its first parameter.', '`extend String { … }` contient la méthode, écrite comme n’importe quelle `fn` avec `self` pour premier paramètre.'),
          T('Inside a text, `"{self.to_upper}!"` puts the capitals and the `!` together.', 'Dans un texte, `"{self.to_upper}!"` met les majuscules et le `!` ensemble.'),
        ],
      },
    ],
  },

  trust: {
    id: 'trust',
    title: T('Trusting your code', 'Faire confiance à son code'),
    blurb: T('Write down what a function needs and what it promises, so a wrong value stops where it starts.', 'Écrire ce qu’une fonction demande et ce qu’elle promet, pour qu’une mauvaise valeur s’arrête là où elle naît.'),
    lessons: [
      {
        id: 'require',
        title: T('What a function needs: require', 'Ce qu’une fonction demande : require'),
        text: {
          en: [
            'The type of a parameter says what kind of value a function takes, but not everything it needs: a divisor must not be zero, a list must not be empty. Kova lets the function write it down in its signature, where every reader sees it: `require`. It comes after the signature and before the body.',
            { code: K`fn divide(a: Int, b: Int) -> Int
    require b != 0 else "you cannot divide by zero"
{
    return a / b
}

fn main {
    print(divide(10, 2))
    print(divide(5, 0))
}`, run: true },
            'When a `require` is false, the program stops. Read the message: the condition, the values it looked at (`b = 0`), and **who called** the function. A broken `require` is the caller’s mistake, so that is where to look. The text after `else` is optional.',
            'Why not a comment? A comment can go out of date. A `require` is checked every time, and a wrong value stops at the first function that received it, not far away where it finally breaks something.',
          ],
          fr: [
            'Le type d’un paramètre dit quel genre de valeur la fonction prend, mais pas tout ce qu’il lui faut : un diviseur ne doit pas valoir zéro, une liste ne doit pas être vide. Kova laisse la fonction l’écrire dans sa signature, où chaque lecteur le voit : `require`. Il vient après la signature et avant le corps.',
            { code: K`fn divide(a: Int, b: Int) -> Int
    require b != 0 else "on ne divise pas par zéro"
{
    return a / b
}

fn main {
    print(divide(10, 2))
    print(divide(5, 0))
}`, run: true },
            'Quand un `require` est faux, le programme s’arrête. Lis le message : la condition, les valeurs regardées (`b = 0`), et **qui a appelé** la fonction. Un `require` cassé est une erreur de l’appelant, c’est donc là qu’il faut chercher. Le texte après `else` est facultatif.',
            'Pourquoi pas un commentaire ? Un commentaire peut devenir faux. Un `require` est vérifié à chaque fois, et une mauvaise valeur s’arrête dans la première fonction qui l’a reçue, pas plus loin là où elle finit par casser quelque chose.',
          ],
        },
        task: T('`average` crashes with a confusing error on an empty list. Add the line `require l.length > 0` after its signature, so that the program prints `5` and then stops because of that contract.', '`average` plante avec une erreur confuse sur une liste vide. Ajoute la ligne `require l.length > 0` après sa signature, pour que le programme affiche `5` puis s’arrête à cause de ce contrat.'),
        stops: 'require l.length > 0',
        starter: K`fn average(l: List<Int>) -> Int {
    var total: Int := 0
    for x in l {
        total += x
    }
    return total / l.length
}

fn main {
    print(average([4, 6]))
    let empty: List<Int> := []
    print(average(empty))
}
`,
        solution: K`fn average(l: List<Int>) -> Int
    require l.length > 0
{
    var total: Int := 0
    for x in l {
        total += x
    }
    return total / l.length
}

fn main {
    print(average([4, 6]))
    let empty: List<Int> := []
    print(average(empty))
}
`,
        expect: '5',
        needs: [{ re: 'require\\s+l\\.length\\s*>\\s*0', say: T('Write `require l.length > 0` between the signature and the `{`.', 'Écris `require l.length > 0` entre la signature et le `{`.') }],
        hints: [
          T('The `require` line goes after `fn average(l: List<Int>) -> Int` and before the opening brace, on its own line.', 'La ligne `require` va après `fn average(l: List<Int>) -> Int` et avant l’accolade ouvrante, sur sa propre ligne.'),
          T('So the opening brace `{` moves to the next line, after the `require`.', 'L’accolade ouvrante `{` passe donc à la ligne suivante, après le `require`.'),
        ],
      },
      {
        id: 'ensure',
        title: T('What a function promises: ensure, check', 'Ce qu’une fonction promet : ensure, check'),
        text: {
          en: [
            '`require` checks what comes in. `ensure` checks what goes out: it is tested when the function returns, and `result` is the value it gives.',
            { code: K`fn average(l: List<Int>) -> Int
    require l.length > 0
    ensure result >= 0
{
    var total: Int := 0
    for x in l {
        total += x
    }
    return total / l.length
}

fn main {
    print(average([4, 6]))
    print(average([4, -9]))
}`, run: true },
            'The first call is fine. The second breaks the promise, and the program says `ensure result >= 0` with `result = -2`. A broken `ensure` is the **function’s own** mistake: either the promise is wrong, or the code is.',
            '`check` states what must be true at one point of the code, anywhere in a function: `check parts.length = 3 else "a date has three parts"`.',
            'Finally, a `test "name" { … }` block next to the code holds `check`s that prove a function works. `kova test file.kova` runs each of them on its own and shows ✅ or ❌. Tests cost nothing in a built program, since `kova run` and `kova build` leave them out. They need a terminal, so this course cannot run them, but you will use them in your own projects.',
          ],
          fr: [
            '`require` vérifie ce qui entre. `ensure` vérifie ce qui sort : il est testé quand la fonction rend sa valeur, et `result` est la valeur rendue.',
            { code: K`fn average(l: List<Int>) -> Int
    require l.length > 0
    ensure result >= 0
{
    var total: Int := 0
    for x in l {
        total += x
    }
    return total / l.length
}

fn main {
    print(average([4, 6]))
    print(average([4, -9]))
}`, run: true },
            'Le premier appel est bon. Le second casse la promesse, et le programme dit `ensure result >= 0` avec `result = -2`. Un `ensure` cassé est une erreur de **la fonction elle-même** : soit la promesse est fausse, soit le code l’est.',
            '`check` dit ce qui doit être vrai à un endroit du code, n’importe où dans une fonction : `check parts.length = 3 else "une date a trois parties"`.',
            'Enfin, un bloc `test "nom" { … }` à côté du code contient des `check` qui prouvent qu’une fonction marche. `kova test fichier.kova` les lance chacun séparément et montre ✅ ou ❌. Les tests ne coûtent rien dans un programme construit : `kova run` et `kova build` les laissent de côté. Ils demandent un terminal, ce cours ne peut donc pas les lancer, mais tu les utiliseras dans tes projets.',
          ],
        },
        task: T('`abs_diff` should give the distance between two numbers, but it has a bug for `4` and `9`. Without fixing it, add the promise `ensure result >= 0`: the program prints `5` and then stops because of the broken promise.', '`abs_diff` devrait donner la distance entre deux nombres, mais elle a un bogue pour `4` et `9`. Sans la corriger, ajoute la promesse `ensure result >= 0` : le programme affiche `5` puis s’arrête à cause de la promesse brisée.'),
        stops: 'ensure result >= 0',
        starter: K`fn abs_diff(a: Int, b: Int) -> Int {
    return a - b
}

fn main {
    print(abs_diff(9, 4))
    print(abs_diff(4, 9))
}
`,
        solution: K`fn abs_diff(a: Int, b: Int) -> Int
    ensure result >= 0
{
    return a - b
}

fn main {
    print(abs_diff(9, 4))
    print(abs_diff(4, 9))
}
`,
        expect: '5',
        needs: [{ re: 'ensure\\s+result\\s*>=\\s*0', say: T('Write `ensure result >= 0` between the signature and the `{`.', 'Écris `ensure result >= 0` entre la signature et le `{`.') }],
        hints: [
          T('Like `require`, `ensure` goes after the signature and before the opening brace.', 'Comme `require`, `ensure` va après la signature et avant l’accolade ouvrante.'),
          T('`result` is the value the function gives back: say it must be at least 0.', '`result` est la valeur que la fonction rend : dis qu’elle doit valoir au moins 0.'),
        ],
      },
    ],
  },

  toolbox: {
    id: 'toolbox',
    title: T('Everyday tools', 'Les outils du quotidien'),
    blurb: T('Sets, dates, JSON, and splitting a program into files.', 'Les ensembles, les dates, le JSON, et couper un programme en fichiers.'),
    lessons: [
      {
        id: 'set',
        title: T('Each value once: Set', 'Chaque valeur une fois : Set'),
        text: {
          en: [
            'A `Set<T>` keeps each value **once**, with no order. It answers one question very fast: “is this value in it?”. A list would have to look at every element. Write a set with `Set[…]`, add with `add`, ask with `contains`.',
            { code: K`fn main {
    var seen: Set<Int> := Set[3]
    seen.add(5)
    seen.add(3)
    print(seen.length)
    print(seen.contains(5))
    print(seen.contains(9))
}`, run: true },
            'Adding `3` twice changed nothing: a set has no duplicates. That is exactly what it is for: removing duplicates, and remembering what you have already seen. An empty set needs its type: `var s: Set<Int> := Set[]`.',
          ],
          fr: [
            'Un `Set<T>` garde chaque valeur **une seule fois**, sans ordre. Il répond très vite à une question : « cette valeur y est-elle ? ». Une liste devrait regarder chaque élément. On écrit un ensemble avec `Set[…]`, on ajoute avec `add`, on demande avec `contains`.',
            { code: K`fn main {
    var seen: Set<Int> := Set[3]
    seen.add(5)
    seen.add(3)
    print(seen.length)
    print(seen.contains(5))
    print(seen.contains(9))
}`, run: true },
            'Ajouter `3` deux fois n’a rien changé : un ensemble n’a pas de doublons. C’est exactement son rôle : supprimer les doublons, et se souvenir de ce qu’on a déjà vu. Un ensemble vide a besoin de son type : `var s: Set<Int> := Set[]`.',
          ],
        },
        task: T('Count how many different numbers `numbers` holds, with a `Set`. Expected: `3`.', 'Compte combien de nombres différents contient `numbers`, avec un `Set`. Attendu : `3`.'),
        starter: T(K`fn main {
    let numbers: List<Int> := [3, 1, 3, 2, 1, 3]
    var seen: Set<Int> := Set[]
    // put every number in seen
    print(seen.length)
}
`, K`fn main {
    let numbers: List<Int> := [3, 1, 3, 2, 1, 3]
    var seen: Set<Int> := Set[]
    // mets chaque nombre dans seen
    print(seen.length)
}
`),
        solution: K`fn main {
    let numbers: List<Int> := [3, 1, 3, 2, 1, 3]
    var seen: Set<Int> := Set[]
    for n in numbers {
        seen.add(n)
    }
    print(seen.length)
}
`,
        expect: '3',
        checks: [[['[3, 1, 3, 2, 1, 3]', '[7, 7, 8, 7, 9, 10, 8]']]],
        needs: [{ re: 'seen\\.add', say: T('Fill the set with `add`.', 'Remplis l’ensemble avec `add`.') }],
        hints: [
          T('A `for n in numbers` loop visits each number.', 'Une boucle `for n in numbers` visite chaque nombre.'),
          T('Inside, `seen.add(n)`: the set keeps each value once, so its `length` counts the different numbers.', 'Dedans, `seen.add(n)` : l’ensemble garde chaque valeur une fois, sa `length` compte donc les nombres différents.'),
        ],
      },
      {
        id: 'dates',
        title: T('Days and weeks: Date', 'Jours et semaines : Date'),
        text: {
          en: [
            'Dates are built into the language. `Date.year(2026) month(11) day(30)` makes the date, and it refuses a date that does not exist. A `Date` knows its `weekday`, and `plus_days`, `plus_months` give another date. `a.days_until(b)` counts the days between two dates.',
            { code: K`fn main {
    let start: Date := Date.year(2026) month(11) day(30)
    let end: Date := start.plus_days(45)
    print(end)
    print(end.weekday)
    print(start.days_until(end))
}`, run: true },
            'A date is written `2026-01-14`, year first, so sorting dates as texts also sorts them in time. `Date.today` is the day on your computer, and `DateTime` adds hours, minutes and seconds (`DateTime.now`). These two depend on the clock, so the examples here use fixed dates.',
          ],
          fr: [
            'Les dates font partie du langage. `Date.year(2026) month(11) day(30)` fabrique la date, et refuse une date qui n’existe pas. Une `Date` connaît son `weekday`, et `plus_days`, `plus_months` donnent une autre date. `a.days_until(b)` compte les jours entre deux dates.',
            { code: K`fn main {
    let start: Date := Date.year(2026) month(11) day(30)
    let end: Date := start.plus_days(45)
    print(end)
    print(end.weekday)
    print(start.days_until(end))
}`, run: true },
            'Une date s’écrit `2026-01-14`, l’année d’abord, donc trier des dates comme des textes les trie aussi dans le temps. `Date.today` est le jour de ton ordinateur, et `DateTime` ajoute heures, minutes et secondes (`DateTime.now`). Ces deux-là dépendent de l’horloge, les exemples d’ici utilisent donc des dates fixes.',
          ],
        },
        task: T('How many days from 30 November 2026 to Christmas, 25 December 2026? Print the number. Expected: `25`.', 'Combien de jours entre le 30 novembre 2026 et Noël, le 25 décembre 2026 ? Affiche le nombre. Attendu : `25`.'),
        starter: T(K`fn main {
    let start: Date := Date.year(2026) month(11) day(30)
    // the days until Christmas
}
`, K`fn main {
    let start: Date := Date.year(2026) month(11) day(30)
    // les jours jusqu’à Noël
}
`),
        solution: K`fn main {
    let start: Date := Date.year(2026) month(11) day(30)
    let christmas: Date := Date.year(2026) month(12) day(25)
    print(start.days_until(christmas))
}
`,
        expect: '25',
        checks: [[['day(30)', 'day(20)']], [['day(25)', 'day(31)']]],
        needs: [{ re: 'days_until', say: T('Count the days with `days_until`.', 'Compte les jours avec `days_until`.') }],
        hints: [
          T('Make the second date the same way: `Date.year(2026) month(12) day(25)`.', 'Fabrique la seconde date de la même façon : `Date.year(2026) month(12) day(25)`.'),
          T('Then `start.days_until(…)` gives the number of days between them.', 'Puis `start.days_until(…)` donne le nombre de jours entre les deux.'),
        ],
      },
      {
        id: 'json',
        title: T('Text that programs share: JSON', 'Le texte que les programmes échangent : JSON'),
        text: {
          en: [
            'JSON is the text format that programs use to exchange data. Kova turns a struct into JSON with `.to_json`, and reads JSON back with `Type.from_json(text)`. Reading can fail (the text may be wrong), so it returns `Book or JsonError`: you know what to do with that.',
            { code: K`struct Book {
    title: String
    pages: Int
}

fn main {
    let b: Book := Book { title := "Kova", pages := 120 }
    print(b.to_json)
    match Book.from_json("""{"title": "Dune", "pages": 412}""") {
        ok(x) => print("{x.title}: {x.pages} pages")
        err(e) => print("bad json: {e}")
    }
}`, run: true },
            'A text between three double quotes `"""…"""` is a **raw** text: nothing inside is special, so JSON needs no escapes. Kova checks the whole shape: a missing field or a number where a text is expected gives an `err`, never a half-filled `Book`.',
          ],
          fr: [
            'Le JSON est le format de texte que les programmes utilisent pour échanger des données. Kova transforme une struct en JSON avec `.to_json`, et relit du JSON avec `Type.from_json(texte)`. La lecture peut échouer (le texte peut être faux), elle rend donc `Book or JsonError` : tu sais quoi en faire.',
            { code: K`struct Book {
    title: String
    pages: Int
}

fn main {
    let b: Book := Book { title := "Kova", pages := 120 }
    print(b.to_json)
    match Book.from_json("""{"title": "Dune", "pages": 412}""") {
        ok(x) => print("{x.title} : {x.pages} pages")
        err(e) => print("json invalide : {e}")
    }
}`, run: true },
            'Un texte entre trois guillemets `"""…"""` est un texte **brut** : rien n’y est spécial, le JSON n’a donc pas besoin d’échappements. Kova vérifie toute la forme : un champ manquant ou un nombre à la place d’un texte donne un `err`, jamais un `Book` à moitié rempli.',
          ],
        },
        task: T('Read the two JSON texts as a `Book`. Print `Kova: 120 pages` for the good one, and `invalid` for the other one (its `pages` is a text). Expected: `Kova: 120 pages`, then `invalid`.', 'Lis les deux textes JSON comme un `Book`. Affiche `Kova : 120 pages` pour le bon, et `invalide` pour l’autre (son `pages` est un texte). Attendu : `Kova : 120 pages`, puis `invalide`.'),
        starter: T(K`struct Book {
    title: String
    pages: Int
}

fn main {
    let good: String := """{"title": "Kova", "pages": 120}"""
    let bad: String := """{"title": "Oops", "pages": "many"}"""
    // read each one and print
}
`, K`struct Book {
    title: String
    pages: Int
}

fn main {
    let good: String := """{"title": "Kova", "pages": 120}"""
    let bad: String := """{"title": "Oups", "pages": "beaucoup"}"""
    // lis chacun et affiche
}
`),
        solution: T(
          K`struct Book {
    title: String
    pages: Int
}

fn main {
    let good: String := """{"title": "Kova", "pages": 120}"""
    let bad: String := """{"title": "Oops", "pages": "many"}"""
    for text in [good, bad] {
        match Book.from_json(text) {
            ok(b) => print("{b.title}: {b.pages} pages")
            err(_) => print("invalid")
        }
    }
}
`,
          K`struct Book {
    title: String
    pages: Int
}

fn main {
    let good: String := """{"title": "Kova", "pages": 120}"""
    let bad: String := """{"title": "Oups", "pages": "beaucoup"}"""
    for text in [good, bad] {
        match Book.from_json(text) {
            ok(b) => print("{b.title} : {b.pages} pages")
            err(_) => print("invalide")
        }
    }
}
`),
        expect: T('Kova: 120 pages\ninvalid', 'Kova : 120 pages\ninvalide'),
        checks: [[['"pages": 120', '"pages": 7']]],
        needs: [{ re: 'from_json', say: T('Read the texts with `Book.from_json`.', 'Lis les textes avec `Book.from_json`.') }],
        hints: [
          T('`Book.from_json(text)` is a `Book or JsonError`: `match` it with `ok(b)` and `err(_)`.', '`Book.from_json(text)` est un `Book or JsonError` : fais-en un `match` avec `ok(b)` et `err(_)`.'),
          T('A loop `for text in [good, bad]` saves writing the `match` twice.', 'Une boucle `for text in [good, bad]` évite d’écrire le `match` deux fois.'),
        ],
      },
      {
        id: 'modules',
        title: T('A program in several files: import', 'Un programme en plusieurs fichiers : import'),
        world: {
          files: {
            'geometry.kova': 'public:\n\nfn area(w: Int, h: Int) -> Int {\n    return w * h\n}\n\nfn perimeter(w: Int, h: Int) -> Int {\n    return 2 * (w + h)\n}\n\nprivate:\n\nfn secret(n: Int) -> Int {\n    return n\n}\n',
          },
        },
        text: {
          en: [
            'A program grows beyond one file by **importing** others. Each file is a module: its name is the file’s name, and it shows the others only what it chooses. Here is a file `geometry.kova`, next to the program:',
            { code: K`// geometry.kova
public:

fn area(w: Int, h: Int) -> Int {
    return w * h
}

fn perimeter(w: Int, h: Int) -> Int {
    return 2 * (w + h)
}

private:

fn secret(n: Int) -> Int {
    return n
}` },
            'In an imported file, everything is **private** unless it is written under `public:`. `private:` hides again what follows. The program imports the module and writes its name before each function it uses:',
            { code: K`import geometry

fn main {
    print(geometry.area(3, 4))
}`, run: true, world: { files: { 'geometry.kova': 'public:\n\nfn area(w: Int, h: Int) -> Int {\n    return w * h\n}\n\nfn perimeter(w: Int, h: Int) -> Int {\n    return 2 * (w + h)\n}\n\nprivate:\n\nfn secret(n: Int) -> Int {\n    return n\n}\n' } } },
            'Here the file `geometry.kova` really exists, in the lesson’s pretend files. A private function is refused, with the file to change:',
            { code: K`import geometry

fn main {
    print(geometry.secret(3))
}`, run: true, world: { files: { 'geometry.kova': 'public:\n\nfn area(w: Int, h: Int) -> Int {\n    return w * h\n}\n\nfn perimeter(w: Int, h: Int) -> Int {\n    return 2 * (w + h)\n}\n\nprivate:\n\nfn secret(n: Int) -> Int {\n    return n\n}\n' } } },
            'Private by default means the inside of a module can change without breaking the files that use it: only what is public is a promise. Kova’s own libraries (`files`, `paths`, `json`…) are modules too, and `import files` works the same way.',
          ],
          fr: [
            'Un programme dépasse un seul fichier en en **important** d’autres. Chaque fichier est un module : son nom est celui du fichier, et il ne montre aux autres que ce qu’il choisit. Voici un fichier `geometry.kova`, à côté du programme :',
            { code: K`// geometry.kova
public:

fn area(w: Int, h: Int) -> Int {
    return w * h
}

fn perimeter(w: Int, h: Int) -> Int {
    return 2 * (w + h)
}

private:

fn secret(n: Int) -> Int {
    return n
}` },
            'Dans un fichier importé, tout est **privé** sauf ce qui est écrit sous `public:`. `private:` cache de nouveau ce qui suit. Le programme importe le module et écrit son nom devant chaque fonction qu’il utilise :',
            { code: K`import geometry

fn main {
    print(geometry.area(3, 4))
}`, run: true, world: { files: { 'geometry.kova': 'public:\n\nfn area(w: Int, h: Int) -> Int {\n    return w * h\n}\n\nfn perimeter(w: Int, h: Int) -> Int {\n    return 2 * (w + h)\n}\n\nprivate:\n\nfn secret(n: Int) -> Int {\n    return n\n}\n' } } },
            'Ici le fichier `geometry.kova` existe vraiment, dans les fichiers simulés de la leçon. Une fonction privée est refusée, avec le fichier à modifier :',
            { code: K`import geometry

fn main {
    print(geometry.secret(3))
}`, run: true, world: { files: { 'geometry.kova': 'public:\n\nfn area(w: Int, h: Int) -> Int {\n    return w * h\n}\n\nfn perimeter(w: Int, h: Int) -> Int {\n    return 2 * (w + h)\n}\n\nprivate:\n\nfn secret(n: Int) -> Int {\n    return n\n}\n' } } },
            'Privé par défaut veut dire que l’intérieur d’un module peut changer sans casser les fichiers qui l’utilisent : seul ce qui est public est une promesse. Les bibliothèques de Kova (`files`, `paths`, `json`…) sont aussi des modules, et `import files` marche de la même façon.',
          ],
        },
        task: T('The module `geometry` is there. Import it, then print the area and the perimeter of a 3 by 4 rectangle, using its functions. Expected: `12`, then `14`.', 'Le module `geometry` est là. Importe-le, puis affiche l’aire et le périmètre d’un rectangle de 3 sur 4, avec ses fonctions. Attendu : `12`, puis `14`.'),
        starter: T(K`// import geometry, then use it
fn main {
}
`, K`// importe geometry, puis utilise-le
fn main {
}
`),
        solution: K`import geometry

fn main {
    print(geometry.area(3, 4))
    print(geometry.perimeter(3, 4))
}
`,
        expect: '12\n14',
        checks: [[['(3, 4))\n    print', '(5, 4))\n    print']]],
        needs: [{ re: 'import\\s+geometry', say: T('Start with `import geometry`.', 'Commence par `import geometry`.') }, { re: 'geometry\\.area', say: T('Use `geometry.area`.', 'Utilise `geometry.area`.') }, { re: 'geometry\\.perimeter', say: T('Use `geometry.perimeter`.', 'Utilise `geometry.perimeter`.') }],
        hints: [
          T('`import geometry` goes at the top of the file, before `fn main`.', '`import geometry` va tout en haut du fichier, avant `fn main`.'),
          T('Call the functions with the module’s name in front: `geometry.area(3, 4)`.', 'Appelle les fonctions avec le nom du module devant : `geometry.area(3, 4)`.'),
        ],
      },
    ],
  },
};
