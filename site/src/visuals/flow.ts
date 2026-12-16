// <pc-flow scenario="sync|repos|learn">: what peerctx does, step by step, as
// packets moving between the pieces. Without the attribute it shows every
// scenario as tabs.
import { Visual, h, s, icon, iconMarkup, define, onVisible, reducedMotion, sleep } from './util';

type Actor = { id: string; label: string; sub: string; x: number; y: number; icon: string; layer: string };
type Step = { path: string[]; label: string; text: string; layer: string };
type Scenario = { id: string; title: string; tagline: string; actors: Actor[]; steps: Step[] };

const SCENARIOS: Scenario[] = [
  {
    id: 'sync',
    title: 'One repo, every agent',
    tagline: 'peerctx sync on a work laptop',
    actors: [
      { id: 'content', label: 'Content repo', sub: 'private Git repo', x: 120, y: 230, icon: 'git', layer: 'source' },
      { id: 'peerctx', label: 'peerctx sync', sub: 'filter · assemble · write', x: 400, y: 230, icon: 'sync', layer: 'global' },
      { id: 'state', label: 'State file', sub: 'SHA-256 per file', x: 400, y: 400, icon: 'database', layer: 'machine' },
      { id: 'claude', label: 'Claude Code', sub: '~/.claude/CLAUDE.md', x: 790, y: 80, icon: 'file', layer: 'agent' },
      { id: 'codex', label: 'Codex', sub: '~/.codex/AGENTS.md', x: 790, y: 230, icon: 'file', layer: 'agent' },
      { id: 'antigravity', label: 'Antigravity', sub: '~/.gemini/AGENTS.md', x: 790, y: 380, icon: 'file', layer: 'agent' },
    ],
    steps: [
      { path: ['content', 'peerctx'], label: 'machines/work-laptop.toml', layer: 'machine', text: 'peerctx reads the machine file: the engagements and agents of this computer. The strictest engagement sets the level, here professional.' },
      { path: ['content', 'peerctx'], label: 'context/*.md', layer: 'global', text: 'Only public and professional context files contribute to the generated instructions. The local clone still contains the original files.' },
      { path: ['peerctx', 'state'], label: 'check hashes', layer: 'machine', text: 'Before it writes, peerctx compares each target with the hash it recorded. A file it did not write, or that you edited, is a conflict and stays untouched.' },
      { path: ['peerctx', 'claude'], label: 'instructions + skills', layer: 'agent', text: 'Claude Code gets the global and machine layers in its instructions file, and the built-in skills in ~/.claude/skills/.' },
      { path: ['peerctx', 'codex'], label: 'instructions + skills', layer: 'agent', text: 'Codex gets the same context in its own file and skills folder.' },
      { path: ['peerctx', 'antigravity'], label: 'instructions + skills', layer: 'agent', text: 'And so does Antigravity. One source, three agents, the same answer to "who am I working with?".' },
      { path: ['peerctx', 'state'], label: 'record SHA-256', layer: 'machine', text: 'peerctx records what it wrote. The next sync updates or removes only those files.' },
    ],
  },
  {
    id: 'repos',
    title: 'Into every repo',
    tagline: 'A folder scope and a repo scope',
    actors: [
      { id: 'content', label: 'Content repo', sub: 'scopes/shop/', x: 110, y: 230, icon: 'git', layer: 'source' },
      { id: 'peerctx', label: 'peerctx sync', sub: 'match scopes', x: 330, y: 230, icon: 'sync', layer: 'global' },
      { id: 'folder', label: '~/repos/acme/shop', sub: 'AGENTS.md · CLAUDE.md', x: 580, y: 90, icon: 'layers', layer: 'folder' },
      { id: 'repo', label: 'shop/orders', sub: 'matched on its remote', x: 580, y: 330, icon: 'git', layer: 'repo' },
      { id: 'claude', label: 'Claude Code', sub: '.claude/rules/peerctx.md', x: 865, y: 180, icon: 'file', layer: 'agent' },
      { id: 'codex', label: 'Codex', sub: 'AGENTS.override.md', x: 865, y: 300, icon: 'file', layer: 'agent' },
      { id: 'antigravity', label: 'Antigravity', sub: '.agents/rules/peerctx.md', x: 865, y: 420, icon: 'file', layer: 'agent' },
    ],
    steps: [
      { path: ['content', 'peerctx'], label: 'scope.toml', layer: 'folder', text: 'A folder scope names its engagement and stacks; a repo scope names its parent and a glob on the Git remote.' },
      { path: ['peerctx', 'folder'], label: 'AGENTS.md + CLAUDE.md', layer: 'folder', text: 'In the mapped folder: AGENTS.md with the engagement, stack and folder layers, and a CLAUDE.md that imports it. Claude Code reads it from every repo below.' },
      { path: ['peerctx', 'repo'], label: '*/shop-orders.git', layer: 'repo', text: 'sync looks for repos under repo_roots and matches each remote. The same repo matches on every machine, wherever it is checked out.' },
      { path: ['repo', 'claude'], label: 'repo layer only', layer: 'agent', text: 'Claude already reads the folder above, so its side door only adds what is missing.' },
      { path: ['repo', 'codex'], label: 'every layer', layer: 'agent', text: "Codex stops at the repo root: its side door holds every layer, with the team's own AGENTS.md on top." },
      { path: ['repo', 'antigravity'], label: 'trigger: always_on', layer: 'agent', text: 'Antigravity gets every layer as a rule that is always on.' },
      { path: ['repo', 'peerctx'], label: 'git worktree add', layer: 'repo', text: 'The side doors sit in .git/info/exclude, so git status stays clean. A post-checkout hook runs peerctx sync --here: a new worktree has its context right away.' },
    ],
  },
  {
    id: 'learn',
    title: 'It learns from use',
    tagline: 'From a guess to your context',
    actors: [
      { id: 'agent', label: 'Your agent', sub: 'in a session', x: 120, y: 230, icon: 'user', layer: 'agent' },
      { id: 'gaps', label: 'interview/gaps.toml', sub: 'what agents guessed', x: 410, y: 90, icon: 'alert', layer: 'engagement' },
      { id: 'interview', label: 'peerctx-interview', sub: 'gaps first', x: 410, y: 370, icon: 'user', layer: 'machine' },
      { id: 'answers', label: 'answers/*.toml', sub: 'in the content repo', x: 650, y: 230, icon: 'file', layer: 'source' },
      { id: 'context', label: 'context/*.md', sub: 'distilled', x: 880, y: 230, icon: 'layers', layer: 'global' },
    ],
    steps: [
      { path: ['agent', 'gaps'], label: 'peerctx gap add', layer: 'engagement', text: 'When an agent has to guess something about you, the global context tells it to record the guess, with the question and why it mattered.' },
      { path: ['gaps', 'interview'], label: 'peerctx coverage', layer: 'machine', text: 'The next interview starts with the domains that have gaps, and asks again about answers that are getting old.' },
      { path: ['interview', 'answers'], label: 'your answers', layer: 'source', text: 'Your answers land in the content repo. The agent commits them only after you read the diff.' },
      { path: ['agent', 'answers'], label: 'peerctx-learn', layer: 'agent', text: 'Feedback you gave during a session that holds beyond one project: peerctx-learn proposes where it belongs, and changes nothing without your OK.' },
      { path: ['answers', 'context'], label: 'peerctx-distill', layer: 'global', text: 'Distill turns answers into a short context and a full profile. No file may be less sensitive than its sources.' },
      { path: ['context', 'agent'], label: 'peerctx sync', layer: 'global', text: 'The next sync puts it in front of every agent. Nobody has to guess again.' },
    ],
  },
];

const AW = 150, AH = 62;

export class PcFlow extends Visual {
  sc!: Scenario;
  svg!: SVGSVGElement;
  trails!: SVGGElement;
  packets!: SVGGElement;
  explain!: HTMLDivElement;
  stepList!: HTMLOListElement;
  playBtn!: HTMLButtonElement;
  idx = -1;
  playing = false;
  token = 0;
  speed = 1;
  actorEls = new Map<string, SVGGElement>();

  render() {
    const only = this.getAttribute('scenario');
    const shown = only ? SCENARIOS.filter((x) => x.id === only) : SCENARIOS;
    const tabs = shown.length > 1
      ? h('div', { class: 'pc-tabs', role: 'group', 'aria-label': 'Scenario' }, shown.map((x, i) =>
          h('button', { type: 'button', class: `pc-tab${i === 0 ? ' on' : ''}`, 'data-id': x.id, onclick: () => this.load(x.id) },
            h('strong', {}, x.title), h('span', {}, x.tagline))))
      : null;

    this.svg = s('svg', { viewBox: '0 0 1000 460', class: 'pc-flow-svg', role: 'img' }) as SVGSVGElement;
    this.explain = h('div', { class: 'pc-flow-explain', 'aria-live': 'polite' });
    this.stepList = h('ol', { class: 'pc-flow-steps' });
    const btn = (name: string, label: string, fn: () => void) => h('button', { class: 'pc-ctl', 'aria-label': label, title: label, onclick: fn }, icon(name));
    this.playBtn = btn('play', 'Play', () => this.toggle());
    const controls = h('div', { class: 'pc-flow-controls' },
      btn('prev', 'Previous step', () => this.go(this.idx - 1)),
      this.playBtn,
      btn('next', 'Next step', () => this.go(this.idx + 1)),
      btn('replay', 'Replay', () => this.go(0, true)),
      h('label', { class: 'pc-speed' }, 'Speed',
        h('select', { onchange: (e: Event) => (this.speed = Number((e.target as HTMLSelectElement).value)) },
          h('option', { value: '0.6' }, 'slow'), h('option', { value: '1', selected: true }, 'normal'), h('option', { value: '1.8' }, 'fast'))),
    );
    this.append(h('div', { class: 'pc-flow' }, tabs,
      h('div', { class: 'pc-flow-stage' }, this.svg),
      h('div', { class: 'pc-flow-bottom' }, h('div', { class: 'pc-flow-left' }, controls, this.explain), this.stepList)));

    this.load(shown[0].id, false);
    onVisible(this, () => this.go(0, !reducedMotion()), 0.35);
  }

  load(id: string, autoplay = true) {
    this.sc = SCENARIOS.find((x) => x.id === id)!;
    this.querySelectorAll<HTMLButtonElement>('.pc-tab').forEach((button) => {
      const selected = button.dataset.id === id;
      button.classList.toggle('on', selected);
      button.setAttribute('aria-pressed', String(selected));
    });
    this.token++;
    this.idx = -1;
    this.drawScene();
    this.stepList.replaceChildren(...this.sc.steps.map((st, i) =>
      h('li', { style: `--c: var(--pc-${st.layer})` },
        h('button', { onclick: () => this.go(i, this.playing) }, h('span', { class: 'n' }, String(i + 1)), h('code', {}, st.label)))));
    this.explain.replaceChildren(h('div', { class: 'pc-flow-intro' }, h('strong', {}, this.sc.title), h('span', {}, this.sc.tagline)));
    if (autoplay) this.go(0, !reducedMotion());
  }

  drawScene() {
    const svg = this.svg;
    svg.replaceChildren();
    this.actorEls.clear();
    svg.setAttribute('aria-label', `${this.sc.title}: ${this.sc.tagline}`);
    svg.append(s('defs', {},
      s('marker', { id: 'pc-arr-live', viewBox: '0 0 10 10', refX: 9, refY: 5, markerWidth: 7, markerHeight: 7, orient: 'auto' }, s('path', { d: 'M0 1 9 5 0 9z', class: 'pc-arr-live' })),
      s('marker', { id: 'pc-arr-old', viewBox: '0 0 10 10', refX: 9, refY: 5, markerWidth: 6, markerHeight: 6, orient: 'auto' }, s('path', { d: 'M0 1 9 5 0 9z', class: 'pc-arr-old' }))));
    const pairs = new Set<string>();
    for (const st of this.sc.steps) for (let i = 0; i < st.path.length - 1; i++) pairs.add([st.path[i], st.path[i + 1]].sort().join('|'));
    const wires = s('g', { class: 'pc-wires' });
    for (const p of pairs) {
      const [a, b] = p.split('|').map((id) => this.actor(id));
      const [x1, y1] = this.edge(a, b), [x2, y2] = this.edge(b, a);
      wires.append(s('line', { x1, y1, x2, y2 }));
    }
    svg.append(wires);
    this.trails = s('g', { class: 'pc-trails' }) as SVGGElement;
    svg.append(this.trails);
    for (const a of this.sc.actors) {
      const w = this.wOf(a);
      const g = s('g', { class: 'pc-actor', transform: `translate(${a.x - w / 2} ${a.y - AH / 2})`, style: `--c: var(--pc-${a.layer})` }) as SVGGElement;
      g.append(
        s('rect', { class: 'pc-actor-box', width: w, height: AH, rx: 10 }),
        s('rect', { class: 'pc-actor-tab', width: 4, height: AH }),
        s('g', { class: 'pc-actor-icon', transform: 'translate(16 21) scale(.8)', html: iconMarkup(a.icon) }),
        s('text', { x: 46, y: 28, class: 'pc-actor-label' }, a.label),
        s('text', { x: 46, y: 46, class: 'pc-actor-sub' }, a.sub),
      );
      svg.append(g);
      this.actorEls.set(a.id, g);
    }
    this.packets = s('g', { class: 'pc-packets' }) as SVGGElement;
    svg.append(this.packets);
  }

  wOf(a: Actor) {
    return Math.max(AW, Math.ceil(Math.max(a.label.length * 8.4, a.sub.length * 6.6) + 60));
  }

  actor(id: string) {
    return this.sc.actors.find((a) => a.id === id)!;
  }

  edge(a: Actor, b: Actor): [number, number] {
    const w = this.wOf(a) / 2 + 4, hh = AH / 2 + 4;
    const dx = b.x - a.x, dy = b.y - a.y;
    const t = Math.min(w / Math.abs(dx || 1e-6), hh / Math.abs(dy || 1e-6));
    return [a.x + dx * t, a.y + dy * t];
  }

  hopPath(a: Actor, b: Actor) {
    const [x1, y1] = this.edge(a, b), [x2, y2] = this.edge(b, a);
    const dx = x2 - x1, dy = y2 - y1, len = Math.hypot(dx, dy) || 1;
    const off = 16;
    const mx = (x1 + x2) / 2 + (-dy / len) * off, my = (y1 + y2) / 2 + (dx / len) * off;
    return `M${x1} ${y1} Q${mx} ${my} ${x2} ${y2}`;
  }

  toggle() {
    this.playing = !this.playing;
    this.updatePlayBtn();
    if (this.playing) this.go(this.idx >= this.sc.steps.length - 1 ? 0 : this.idx + 1, true);
    else this.token++;
  }

  updatePlayBtn() {
    this.playBtn.replaceChildren(icon(this.playing ? 'pause' : 'play'));
    this.playBtn.title = this.playing ? 'Pause' : 'Play';
    this.playBtn.setAttribute('aria-label', this.playBtn.title);
  }

  async go(i: number, play = this.playing) {
    const steps = this.sc.steps;
    i = Math.max(0, Math.min(i, steps.length - 1));
    const my = ++this.token;
    this.playing = play;
    this.updatePlayBtn();
    this.trails.replaceChildren();
    this.packets.replaceChildren();
    for (let k = 0; k < i; k++) this.drawTrail(steps[k]);
    this.idx = i;
    this.markStep(i);
    await this.playStep(steps[i], my);
    if (my !== this.token) return;
    if (this.playing && i < steps.length - 1) {
      await sleep(Math.min(5200, 1400 + steps[i].text.length * 22) / this.speed);
      if (my === this.token && this.playing) this.go(i + 1, true);
    } else if (this.playing) {
      this.playing = false;
      this.updatePlayBtn();
    }
  }

  // On a narrow screen the stage scrolls sideways: keep the current step in view.
  follow(st: Step) {
    const stage = this.svg.parentElement;
    if (!stage || stage.scrollWidth <= stage.clientWidth + 1) return;
    const xs = st.path.map((id) => this.actor(id).x);
    const mid = (Math.min(...xs) + Math.max(...xs)) / 2;
    const scale = stage.scrollWidth / 1000;
    stage.scrollTo({ left: mid * scale - stage.clientWidth / 2, behavior: reducedMotion() ? 'auto' : 'smooth' });
  }

  markStep(i: number) {
    const st = this.sc.steps[i];
    this.stepList.querySelectorAll('li').forEach((li, k) => {
      li.classList.toggle('done', k < i);
      li.classList.toggle('cur', k === i);
    });
    this.actorEls.forEach((g, id) => {
      g.classList.toggle('active', st.path.includes(id));
      g.classList.remove('arrive');
    });
    this.follow(st);
    this.explain.replaceChildren(
      h('div', { class: 'pc-flow-card', style: `--c: var(--pc-${st.layer})` },
        h('div', { class: 'pc-flow-count' }, `Step ${i + 1} of ${this.sc.steps.length}`),
        h('code', { class: 'pc-flow-label' }, st.label),
        h('p', {}, st.text)));
  }

  drawTrail(st: Step) {
    for (let k = 0; k < st.path.length - 1; k++) {
      const d = this.hopPath(this.actor(st.path[k]), this.actor(st.path[k + 1]));
      this.trails.append(s('path', { d, class: 'pc-trail old', 'marker-end': 'url(#pc-arr-old)' }));
    }
  }

  async playStep(st: Step, my: number) {
    const pkt = s('g', { class: 'pc-packet' });
    const text = s('text', { 'text-anchor': 'middle', y: -17 }, st.label);
    const tag = s('rect', { y: -31, height: 20, rx: 5 });
    pkt.append(s('line', { x1: 0, y1: -11, x2: 0, y2: -5, class: 'pc-packet-stem' }), tag, text, s('circle', { r: 4.5, class: 'pc-packet-dot' }));
    this.packets.append(pkt);
    const tw = (text as SVGTextElement).getComputedTextLength?.() || st.label.length * 7;
    tag.setAttribute('x', String(-tw / 2 - 7));
    tag.setAttribute('width', String(tw + 14));

    for (let k = 0; k < st.path.length - 1; k++) {
      if (my !== this.token) return;
      const a = this.actor(st.path[k]), b = this.actor(st.path[k + 1]);
      const path = s('path', { d: this.hopPath(a, b), class: 'pc-trail live' }) as SVGPathElement;
      this.trails.append(path);
      const len = path.getTotalLength();
      path.style.strokeDasharray = `${len}`;
      path.style.strokeDashoffset = `${len}`;
      const dur = (reducedMotion() ? 1 : Math.max(650, Math.min(1500, len * 2.4))) / this.speed;
      await new Promise<void>((done) => {
        const t0 = performance.now();
        const tick = (t: number) => {
          if (my !== this.token) return done();
          const p = Math.min(1, (t - t0) / dur);
          const e = p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2;
          const pt = path.getPointAtLength(len * e);
          pkt.setAttribute('transform', `translate(${pt.x} ${pt.y})`);
          path.style.strokeDashoffset = `${len * (1 - e)}`;
          if (p < 1) requestAnimationFrame(tick);
          else done();
        };
        requestAnimationFrame(tick);
      });
      path.setAttribute('marker-end', 'url(#pc-arr-live)');
      const target = this.actorEls.get(b.id);
      if (target) {
        target.classList.remove('arrive');
        void target.getBoundingClientRect();
        target.classList.add('arrive');
      }
    }
    if (my !== this.token) return;
    pkt.classList.add('landed');
  }
}

define('pc-flow', PcFlow);
