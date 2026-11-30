// The course page: a home with the trail of lessons, a lesson view with an editor, and a free playground.
import './learn.css';
import { chapters, flat } from './lessons.js';
import { makeEditor, highlight } from './editor.js';
import { makeRunner } from './runner.js';
import { verify } from './checks.js';
import { topbar, wireTopbar } from './topbar.js';

const root = document.getElementById('learn');
const lang = root.dataset.lang === 'fr' ? 'fr' : 'en';
const base = root.dataset.base;
const run = makeRunner(root.dataset.wasm);

// ---------------------------------------------------------------- text

// Arrows drawn as SVG (a text arrow sits off-centre in most fonts); they take the button's colour.
const arrow = (dir) => `<svg class="arrow" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="${dir === 'left' ? 'M13 8H3m5-5L3 8l5 5' : 'M3 8h10M8 3l5 5-5 5'}" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
const resetIcon = '<svg class="arrow" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 8a5 5 0 1 0 1.6-3.7M3 2.5v3h3" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>';
const UI = {
  en: {
    docs: 'Documentation',
    home: 'Course',
    play: 'Playground',
    run: 'Run',
    running: 'Running…',
    reset: 'Start again',
    resetTip: 'Put the starting code back (Ctrl+Z brings yours back)',
    hint: 'Hint',
    solution: 'Show the solution',
    useSolution: 'Put it in the editor',
    next: 'Next lesson',
    prev: 'Previous',
    finish: 'Finish the course',
    start: 'Start the course',
    resume: 'Continue',
    output: 'Output',
    outputEmpty: 'Press Run (or Ctrl+Enter): the output appears here.',
    task: 'Your turn',
    example: 'Example:',
    answer: 'What Kova answers:',
    toExercise: 'Go to the exercise',
    backToCourse: 'Review the lesson',
    good: 'Correct. The output is exactly what the lesson asks for.',
    different: 'Not quite yet. Compare:',
    mustStop: 'Here the program must print what comes first, then stop with this error:',
    expected: 'Expected',
    got: 'Your program printed',
    nothing: '(nothing)',
    keepLine: 'Keep the line {line} as it is: the page changes it to test your code with other values.',
    worksOnce: 'It works for the starting values, but not for others. With {change}:',
    timeout: 'The program ran for more than 5 seconds, so the playground stopped it. A loop that never ends is the usual cause.',
    deep: 'The program went too deep: too many calls inside each other. The playground allows a few hundred; a built Kova program goes much further.',
    crashed: 'The playground stopped unexpectedly:',
    cut: 'The output was cut after 200 KB.',
    chapter: 'Chapter',
    lesson: 'Lesson',
    of: 'of',
    done: 'done',
    free: 'Write anything. Nothing is checked here: this is your workbench.',
    tagline: 'Learn Kova by writing it.',
    lead: 'A step-by-step course that runs in your browser. Write real Kova, run it instantly, and learn from the compiler’s own messages. Nothing to install.',
    heroNote: 'This is the real compiler, compiled to WebAssembly. Change the code and run it again.',
    trail: 'The trail',
    trailLead: `${flat.length} lessons, each one a small program to write. Every solution is checked by the compiler itself, so what you learn is what Kova does.`,
    afterTitle: 'And after the course?',
    afterText: 'Install Kova to build real programs: command lines, servers, windows and phone apps from the same file.',
    install: 'Install Kova',
    guide: 'Read the language guide',
    shortcut: 'Ctrl+Enter runs the program',
    review: 'Review the course',
    reached: 'You reached the end of the course.',
    reachedText: 'You can read errors, store and compare values, repeat, write functions, use lists and maps, describe your own types, handle missing values and errors, lend a value to change it, read and write files, share code between types and files, and state what your functions promise. The language guide goes further: ownership in depth, concurrency, the web, windows.',
    lessonsDone: 'lessons done',
    solutionTitle: 'The solution',
    theme: 'Switch between light and dark',
  },
  fr: {
    docs: 'Documentation',
    home: 'Cours',
    play: 'Atelier',
    run: 'Exécuter',
    running: 'Exécution…',
    reset: 'Recommencer',
    resetTip: 'Remet le code de départ (Ctrl+Z ramène le tien)',
    hint: 'Indice',
    solution: 'Voir la solution',
    useSolution: 'La mettre dans l’éditeur',
    next: 'Leçon suivante',
    prev: 'Précédente',
    finish: 'Terminer le cours',
    start: 'Commencer le cours',
    resume: 'Continuer',
    output: 'Sortie',
    outputEmpty: 'Appuie sur Exécuter (ou Ctrl+Entrée) : la sortie apparaît ici.',
    task: 'À toi de jouer',
    example: 'Exemple\u00a0:',
    answer: 'Ce que répond Kova\u00a0:',
    toExercise: 'Passer à l’exercice',
    backToCourse: 'Revoir le cours',
    good: 'Correct. La sortie est exactement celle que demande la leçon.',
    different: 'Pas encore tout à fait. Compare :',
    mustStop: 'Ici le programme doit afficher ce qui précède, puis s’arrêter avec cette erreur :',
    expected: 'Attendu',
    got: 'Ton programme a affiché',
    nothing: '(rien)',
    keepLine: 'Garde la ligne {line} telle quelle : la page la change pour tester ton code avec d’autres valeurs.',
    worksOnce: 'Ça marche pour les valeurs de départ, mais pas pour d’autres. Avec {change} :',
    timeout: 'Le programme a tourné plus de 5 secondes : l’atelier l’a arrêté. Une boucle qui ne finit jamais en est la cause habituelle.',
    deep: 'Le programme est allé trop profond : trop d’appels les uns dans les autres. L’atelier en autorise quelques centaines ; un programme Kova construit va bien plus loin.',
    crashed: 'L’atelier s’est arrêté de façon inattendue :',
    cut: 'La sortie a été coupée après 200 Ko.',
    chapter: 'Chapitre',
    lesson: 'Leçon',
    of: 'sur',
    done: 'faite',
    free: 'Écris ce que tu veux. Rien n’est vérifié ici : c’est ton établi.',
    tagline: 'Apprends Kova en l’écrivant.',
    lead: 'Un cours pas à pas qui s’exécute dans ton navigateur. Écris du vrai Kova, lance-le tout de suite, et apprends grâce aux messages du compilateur lui-même. Rien à installer.',
    heroNote: 'C’est le vrai compilateur, compilé en WebAssembly. Modifie le code et relance-le.',
    trail: 'Le parcours',
    trailLead: `${flat.length} leçons, chacune est un petit programme à écrire. Chaque solution est vérifiée par le compilateur lui-même : ce que tu apprends est ce que Kova fait.`,
    afterTitle: 'Et après le cours ?',
    afterText: 'Installe Kova pour construire de vrais programmes : lignes de commande, serveurs, fenêtres et applications mobiles depuis le même fichier.',
    install: 'Installer Kova',
    guide: 'Lire le guide du langage',
    shortcut: 'Ctrl+Entrée exécute le programme',
    review: 'Revoir le cours',
    reached: 'Tu es arrivé au bout du cours.',
    reachedText: 'Tu sais lire les erreurs, ranger et comparer des valeurs, répéter, écrire des fonctions, utiliser listes et maps, décrire tes propres types, traiter valeurs absentes et erreurs, prêter une valeur pour la modifier, lire et écrire des fichiers, partager du code entre types et fichiers, et dire ce que tes fonctions promettent. Le guide du langage va plus loin : la possession en détail, la concurrence, le web, les fenêtres.',
    lessonsDone: 'leçons faites',
    solutionTitle: 'La solution',
    theme: 'Passer du clair au sombre',
  },
}[lang];

const pick = (x) => (typeof x === 'string' ? x : x[lang]);
// The files and keyboard a lesson makes up for the programs it runs (`world`: { files: { name: text }, input }).
const worldOf = (x) => (x?.world ? ('en' in x.world ? pick(x.world) : x.world) : undefined);
const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const inline = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');

// ---------------------------------------------------------------- progress

const KEY = 'kova-learn-v1';
let saved = { done: {}, drafts: {}, play: '' };
try {
  saved = { ...saved, ...JSON.parse(localStorage.getItem(KEY) || '{}') };
} catch {}
const save = () => {
  try {
    localStorage.setItem(KEY, JSON.stringify(saved));
  } catch {}
};
const doneCount = () => flat.filter((l) => saved.done[l.id]).length;

// ---------------------------------------------------------------- pieces

// A cut stone: its facets light up when the lesson is done.
const gem = (state) => `<svg class="gem gem-${state}" viewBox="0 0 24 24" aria-hidden="true">
  <path class="g-outer" d="M12 1.5 22.5 12 12 22.5 1.5 12Z"/>
  <path class="g-top" d="M12 1.5 22.5 12 12 12Z"/>
  <path class="g-left" d="M12 1.5 1.5 12 12 12Z"/>
  <path class="g-bottom" d="M1.5 12H22.5L12 22.5Z"/>
</svg>`;

const header = (current, extra = '') => `<header class="kv-bar">${topbar({ base, lang, current, extra })}</header>`;

// What a failed extra check tells the learner (see checks.js).
function problem(bad) {
  if (bad.kind === 'need') return `<p class="verdict diff"><span>${esc(bad.say)}</span></p>`;
  if (bad.kind === 'keep') return `<p class="verdict diff"><span>${UI.keepLine.replace('{line}', `<code>${esc(bad.line)}</code>`)}</span></p>`;
  const nothing = bad.got === null ? UI.nothing : esc(bad.got);
  return `<div class="verdict diff"><p>${UI.worksOnce.replace('{change}', `<code>${esc(bad.change)}</code>`)}</p><div class="cols"><div><h4>${UI.expected}</h4><pre>${esc(bad.want)}</pre></div><div><h4>${UI.got}</h4><pre>${nothing}</pre></div></div></div>`;
}

function output(r, expect, stops) {
  // What the page shows in the output panel for a finished run.
  if (r.timeout) return { html: `<p class="note bad">${UI.timeout}</p>`, ok: false };
  if (r.crashed === 'deep') return { html: `<p class="note bad">${UI.deep}</p>`, ok: false };
  if (r.crashed) return { html: `<p class="note bad">${UI.crashed} <code>${esc(r.crashed)}</code></p>`, ok: false };
  const cut = r.cut ? `<p class="note">${UI.cut}</p>` : '';
  const text = r.out ? `<pre class="out">${esc(r.out)}</pre>` : '';
  const err = r.err ? `<pre class="err">${esc(r.err)}</pre>` : '';
  let verdict = '';
  let ok = false;
  if (stops !== undefined) {
    // An exercise whose program must stop with this error, after printing what `expect` says.
    ok = !r.ok && !!r.err && r.err.includes(stops) && r.out.replace(/\n$/, '') === (expect ?? '');
    const want = (expect ? expect + '\n' : '') + '⛔ ' + stops;
    verdict = ok
      ? `<p class="verdict good">${UI.good}</p>`
      : `<div class="verdict diff"><p>${UI.mustStop}</p><div class="cols"><div><h4>${UI.expected}</h4><pre>${esc(want)}</pre></div><div><h4>${UI.got}</h4><pre>${r.out ? esc(r.out.replace(/\n$/, '')) : UI.nothing}${r.ok ? '' : '\n⛔ ' + esc((r.err || '').split('\n')[0].replace(/^[^:]*: ?/, ''))}</pre></div></div></div>`;
  } else if (expect !== undefined && r.ok) {
    ok = r.out.replace(/\n$/, '') === expect;
    verdict = ok
      ? `<p class="verdict good">${UI.good}</p>`
      : `<div class="verdict diff"><p>${UI.different}</p><div class="cols"><div><h4>${UI.expected}</h4><pre>${esc(expect)}</pre></div><div><h4>${UI.got}</h4><pre>${r.out ? esc(r.out.replace(/\n$/, '')) : UI.nothing}</pre></div></div></div>`;
  }
  return { html: text + err + cut + verdict, ok };
}

// ---------------------------------------------------------------- home

function home() {
  const n = doneCount();
  const nextLesson = flat.find((l) => !saved.done[l.id]) ?? flat[0];
  const finished = n === flat.length;
  const label = finished ? UI.review : n > 0 ? UI.resume : UI.start;
  root.innerHTML = `${header('course')}
  <main class="home">
    <section class="hero">
      <div class="hero-text">
        <h1>${UI.tagline}</h1>
        <p class="lead">${UI.lead}</p>
        <div class="cta">
          <a class="button primary" href="#/${nextLesson.id}">${label}</a>
          <a class="button" href="${base}${lang === 'fr' ? '/fr' : ''}/start/install/">${UI.install}</a>
        </div>
        ${n ? `<p class="count">${n} / ${flat.length} ${UI.lessonsDone}</p>` : ''}
      </div>
      <div class="bench hero-bench">
        <div class="bench-head"><span>main.kova</span><button class="run" id="run" type="button">${UI.run}</button></div>
        <div class="editor" id="editor"></div>
        <div class="result" id="result" aria-live="polite"><p class="empty">${UI.heroNote}</p></div>
      </div>
    </section>
    ${finished ? `<section class="after finished">
      <h2>${UI.reached}</h2>
      <p>${UI.reachedText}</p>
      <div class="cta"><a class="button primary" href="${base}${lang === 'fr' ? '/fr' : ''}/start/install/">${UI.install}</a><a class="button" href="${base}${lang === 'fr' ? '/fr' : ''}/guide/values/">${UI.guide}</a></div>
    </section>` : ''}
    <section class="trail" aria-labelledby="trail-title">
      <h2 id="trail-title">${UI.trail}</h2>
      <p class="trail-lead">${UI.trailLead}</p>
      <ol class="chapters">
        ${chapters
          .map(
            (c, ci) => `<li class="chapter">
          <div class="chapter-head"><span class="chapter-no">${ci + 1}</span><div><h3>${pick(c.title)}</h3><p>${pick(c.blurb)}</p></div></div>
          <ol class="lessons">
            ${c.lessons
              .map((l) => {
                const d = saved.done[l.id];
                const here = l === nextLesson;
                return `<li><a href="#/${l.id}" class="${d ? 'is-done' : ''} ${here ? 'is-next' : ''}">${gem(d ? 'done' : here ? 'now' : 'todo')}<span>${pick(l.title)}</span></a></li>`;
              })
              .join('')}
          </ol></li>`,
          )
          .join('')}
      </ol>
    </section>
    ${finished ? '' : `<section class="after">
      <h2>${UI.afterTitle}</h2>
      <p>${UI.afterText}</p>
      <div class="cta"><a class="button primary" href="${base}${lang === 'fr' ? '/fr' : ''}/start/install/">${UI.install}</a><a class="button" href="${base}${lang === 'fr' ? '/fr' : ''}/guide/values/">${UI.guide}</a></div>
    </section>`}
  </main>`;
  const demo = 'fn main {\n    let name: String := "Kova"\n    for i in 1..=3 {\n        print("Hello from {name}, take {i}")\n    }\n}\n';
  workbench({ code: demo, label: 'main.kova' }).go();
}

// ---------------------------------------------------------------- the editor and its output

// Wires `#editor`, `#run` and `#result`; `lesson` (optional) adds the check and what follows a success.
function workbench({ code, lesson, label }) {
  const result = document.getElementById('result');
  const button = document.getElementById('run');
  let busy = false;
  const editor = makeEditor(document.getElementById('editor'), {
    doc: code,
    label,
    onRun: go,
    onChange: (text) => {
      queueMicrotask(() => editor.clearMarks()); // an error shown for the old text would lie once it changes
      if (lesson) saved.drafts[lesson.id] = text;
      else if (!document.querySelector('.hero')) saved.play = text;
      save();
    },
  });
  async function go() {
    if (busy) return;
    busy = true;
    button.disabled = true;
    button.textContent = UI.running;
    editor.clearMarks();
    const world = worldOf(lesson);
    const r = await run(editor.get(), { french: lang === 'fr', world });
    busy = false;
    button.disabled = false;
    button.textContent = UI.run;
    if (r.diags?.length) editor.mark(r.diags);
    let shown = output(r, lesson && pick(lesson.expect), lesson?.stops && pick(lesson.stops));
    if (shown.ok && lesson && (lesson.checks || lesson.needs)) {
      const bad = await verify(lesson, editor.get(), pick(lesson.solution), (src, o) => run(src, { ...o, world }), lang === 'fr', pick);
      if (bad) shown = { html: output(r).html + problem(bad), ok: false };
    }
    result.innerHTML = shown.html;
    result.classList.toggle('has-error', !!(r.err || r.timeout || r.crashed));
    if (shown.ok && lesson) {
      const first = !saved.done[lesson.id];
      saved.done[lesson.id] = 1;
      save();
      document.dispatchEvent(new CustomEvent('solved', { detail: { first } }));
    }
  }
  button.addEventListener('click', go);
  return { editor, go };
}

// ---------------------------------------------------------------- a lesson

const siblingsOf = (chapter, id) =>
  chapter.lessons
    .map((l) => `<a href="#/${l.id}" class="${l.id === id ? 'here' : ''}" aria-label="${esc(pick(l.title))}" title="${esc(pick(l.title))}">${gem(saved.done[l.id] ? 'done' : l.id === id ? 'now' : 'todo')}</a>`)
    .join('');

// Step 1 of a lesson: the course, with its examples and no editor, so that nothing is there to copy.
function courseView(id) {
  const i = flat.findIndex((l) => l.id === id);
  const lesson = flat[i];
  const chapter = chapters.find((c) => c.id === lesson.chapter);
  const prev = flat[i - 1];
  const body = pick(lesson.text)
    .map((p) => (typeof p === 'string' ? `<p>${inline(p)}</p>` : `<p class="sample-label">${UI.example}</p><pre class="sample"><code>${highlight(p.code)}</code></pre>${p.run ? `<p class="sample-label">${UI.answer}</p><div class="live" data-code="${esc(p.code)}"${p.world ? ` data-world="${esc(JSON.stringify(worldOf(p)))}"` : ''}></div>` : ''}`))
    .join('');
  root.innerHTML = `${header('course', `<div class="siblings" aria-label="${pick(chapter.title)}">${siblingsOf(chapter, id)}</div>`)}
  <main class="lesson course-only">
    <article class="story">
      <p class="where">${UI.chapter} ${chapters.indexOf(chapter) + 1} · ${pick(chapter.title)}</p>
      <h1>${pick(lesson.title)}</h1>
      ${body}
    </article>
    <nav class="pager">
      ${prev ? `<a class="button" href="#/${prev.id}">${arrow('left')}${UI.prev}</a>` : '<span></span>'}
      <a class="button primary" href="#/${id}/exo">${UI.toExercise}${arrow('right')}</a>
    </nav>
  </main>`;
  // An example marked `run` shows what the real compiler answers, in the reader's language.
  root.querySelectorAll('.live').forEach(async (box) => {
    const r = await run(box.dataset.code, { french: lang === 'fr', world: box.dataset.world ? JSON.parse(box.dataset.world) : undefined });
    if (box.isConnected) box.innerHTML = output(r).html;
  });
}

// Step 2: the exercise: the task, the editor, the hints.
function lessonView(id) {
  const i = flat.findIndex((l) => l.id === id);
  const lesson = flat[i];
  const chapter = chapters.find((c) => c.id === lesson.chapter);
  const next = flat[i + 1];
  root.innerHTML = `${header('course', `<div class="siblings" aria-label="${pick(chapter.title)}">${siblingsOf(chapter, id)}</div>`)}
  <main class="lesson">
    <article class="story">
      <p class="where">${UI.chapter} ${chapters.indexOf(chapter) + 1} · ${pick(chapter.title)}</p>
      <h1>${pick(lesson.title)}</h1>
      <p><a class="button small" href="#/${id}">${arrow('left')}${UI.backToCourse}</a></p>
      <div class="task"><h2>${UI.task}</h2><p>${inline(pick(lesson.task))}</p></div>
      <div class="helps">
        <div id="hints"></div>
        <div class="help-actions">
          <button class="button small" id="hint" type="button"></button>
          <button class="button small" id="solution" type="button" hidden>${UI.solution}</button>
        </div>
        <div id="solution-box"></div>
      </div>
    </article>
    <section class="bench" aria-label="Editor">
      <div class="bench-head"><span>main.kova</span><span class="hint-keys">${UI.shortcut}</span><button class="button small" id="reset" type="button" title="${UI.resetTip}">${resetIcon}${UI.reset}</button><button class="run" id="run" type="button">${UI.run}</button></div>
      <div class="editor" id="editor"></div>
      <div class="result" id="result" aria-live="polite"><p class="empty">${UI.outputEmpty}</p></div>
    </section>
    <nav class="pager">
      <span></span>
      ${next ? `<a class="button ${saved.done[id] ? 'primary' : ''}" id="next" href="#/${next.id}">${UI.next}${arrow('right')}</a>` : `<a class="button ${saved.done[id] ? 'primary' : ''}" href="#/">${UI.finish}</a>`}
    </nav>
  </main>`;

  const { editor } = workbench({ code: saved.drafts[id] ?? pick(lesson.starter), lesson, label: pick(lesson.title) });
  const hints = document.getElementById('hints');
  const hintButton = document.getElementById('hint');
  const solutionButton = document.getElementById('solution');
  let shown = 0;
  const hintLabel = () => {
    hintButton.textContent = `${UI.hint} ${Math.min(shown + 1, lesson.hints.length)} / ${lesson.hints.length}`;
    hintButton.hidden = shown >= lesson.hints.length;
    solutionButton.hidden = shown < lesson.hints.length;
  };
  hintLabel();
  hintButton.addEventListener('click', () => {
    hints.insertAdjacentHTML('beforeend', `<p class="hint">${inline(pick(lesson.hints[shown]))}</p>`);
    shown++;
    hintLabel();
  });
  solutionButton.addEventListener('click', () => {
    document.getElementById('solution-box').innerHTML = `<div class="reveal"><h3>${UI.solutionTitle}</h3><pre class="sample"><code>${highlight(pick(lesson.solution))}</code></pre><button class="button small" id="use" type="button">${UI.useSolution}</button></div>`;
    solutionButton.hidden = true;
    document.getElementById('use').addEventListener('click', () => {
      editor.set(pick(lesson.solution));
      editor.focus();
    });
  });
  document.getElementById('reset').addEventListener('click', () => {
    editor.set(pick(lesson.starter));
    editor.clearMarks();
    document.getElementById('result').innerHTML = `<p class="empty">${UI.outputEmpty}</p>`;
    editor.focus();
  });
}

// ---------------------------------------------------------------- the playground

function playground() {
  root.innerHTML = `${header('play')}
  <main class="play">
    <p class="free">${UI.free}</p>
    <section class="bench" aria-label="Editor">
      <div class="bench-head"><span>main.kova</span><span class="hint-keys">${UI.shortcut}</span><button class="run" id="run" type="button">${UI.run}</button></div>
      <div class="editor" id="editor"></div>
      <div class="result" id="result" aria-live="polite"><p class="empty">${UI.outputEmpty}</p></div>
    </section>
  </main>`;
  workbench({ code: saved.play || 'fn main {\n    print("Hello!")\n}\n', label: 'main.kova' });
}

// ---------------------------------------------------------------- celebration and routing

document.addEventListener('solved', ({ detail }) => {
  const gems = document.querySelectorAll('.siblings a.here .gem');
  gems.forEach((g) => g.setAttribute('class', 'gem gem-done pop'));
  document.getElementById('next')?.classList.add('primary');
  if (detail.first) document.getElementById('result')?.classList.add('shine');
});

function route() {
  const full = location.hash.replace(/^#\/?/, '');
  const exercise = full.endsWith('/exo');
  const hash = exercise ? full.slice(0, -4) : full;
  if (hash === 'play') playground();
  else if (flat.some((l) => l.id === hash)) (exercise ? lessonView : courseView)(hash);
  else home();
  window.scrollTo(0, 0);
  document.title = (hash && flat.find((l) => l.id === hash) ? pick(flat.find((l) => l.id === hash).title) + ' · ' : '') + 'Kova';
  wireTopbar(root, { base, lang });
}
addEventListener('hashchange', route);
route();
