// <pc-disclosure>: which context files reach which machine. Pick a machine;
// files more sensitive than its strictest engagement stay in the repo.
import { Visual, h, icon, define } from './util';

const LEVELS = ['public', 'professional', 'private'] as const;
type Level = (typeof LEVELS)[number];

const FILES: { name: string; level: Level; text: string }[] = [
  { name: 'context/10-about-me.md', level: 'public', text: 'Role, stack, languages' },
  { name: 'context/20-working-with-me.md', level: 'professional', text: 'How agents should work with you' },
  { name: 'context/30-code-style.md', level: 'professional', text: 'Defaults beyond the style banks' },
  { name: 'context/40-home.md', level: 'private', text: 'Homelab, side projects, family' },
];

const MACHINES: { name: string; engagements: string; level: Level }[] = [
  { name: 'laptop', engagements: 'self', level: 'private' },
  { name: 'work-laptop', engagements: 'self, acme', level: 'professional' },
  { name: 'demo', engagements: 'talk', level: 'public' },
];

const rank = (l: Level) => LEVELS.indexOf(l);

export class PcDisclosure extends Visual {
  private body!: HTMLDivElement;

  render() {
    const tabs = h('div', { class: 'pc-tabs', role: 'group', 'aria-label': 'Machine' }, MACHINES.map((m, i) =>
      h('button', { type: 'button', class: `pc-tab${i === 1 ? ' on' : ''}`, 'data-name': m.name, onclick: () => this.show(i) },
        h('strong', {}, m.name), h('span', {}, `engagements: ${m.engagements}`))));
    this.body = h('div', { class: 'pc-disc-body' });
    this.append(h('div', { class: 'pc-disc' }, tabs, this.body));
    this.show(1);
  }

  private show(i: number) {
    const m = MACHINES[i];
    this.querySelectorAll<HTMLButtonElement>('.pc-tab').forEach((button) => {
      const selected = button.dataset.name === m.name;
      button.classList.toggle('on', selected);
      button.setAttribute('aria-pressed', String(selected));
    });
    const kept = FILES.filter((f) => rank(f.level) <= rank(m.level)).length;
    this.body.replaceChildren(
      h('ul', { class: 'pc-disc-files' }, FILES.map((f) => {
        const ok = rank(f.level) <= rank(m.level);
        return h('li', { class: ok ? 'in' : 'out', style: `--c: var(--pc-level-${f.level})` },
          icon(ok ? 'check' : 'lock'),
          h('code', {}, f.name),
          h('span', { class: 'pc-disc-text' }, ok ? f.text : `above ${m.level}: stays in the repo`),
          h('span', { class: 'pc-disc-level' }, f.level));
      })),
      h('div', { class: 'pc-disc-out' },
        icon('arrow'),
        h('div', {},
          h('strong', {}, `${kept} of ${FILES.length} files`),
          h('span', {}, `level ${m.level}, the strictest engagement on ${m.name}`))),
    );
  }
}

define('pc-disclosure', PcDisclosure);
