// Small DOM helpers shared by the visuals. No framework: every visual is a
// custom element in the light DOM, so it works in plain Markdown pages too.

import { ICONS } from './icons';

type Attrs = Record<string, any>;
type Child = Node | string | number | false | null | undefined | Child[];

function apply(el: Element, attrs: Attrs) {
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2), v);
    else if (k === 'style' && typeof v === 'object') Object.assign((el as HTMLElement).style, v);
    else if (k === 'html') el.innerHTML = v;
    else el.setAttribute(k, v === true ? '' : String(v));
  }
}

function append(el: Element, children: Child[]) {
  for (const c of children.flat(Infinity as 1)) {
    if (c === false || c === null || c === undefined) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
}

export function h<K extends keyof HTMLElementTagNameMap>(tag: K, attrs: Attrs = {}, ...children: Child[]) {
  const el = document.createElement(tag);
  apply(el, attrs);
  append(el, children);
  return el;
}

export const SVGNS = 'http://www.w3.org/2000/svg';
export function s(tag: string, attrs: Attrs = {}, ...children: Child[]): SVGElement {
  const el = document.createElementNS(SVGNS, tag) as SVGElement;
  apply(el, attrs);
  append(el, children);
  return el;
}

export const reducedMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

// Runs cb once, the first time el scrolls into view.
export function onVisible(el: Element, cb: () => void, threshold = 0.15) {
  if (!('IntersectionObserver' in window)) return cb();
  const io = new IntersectionObserver(
    (entries) => {
      if (entries.some((e) => e.isIntersecting)) {
        io.disconnect();
        cb();
      }
    },
    { threshold },
  );
  io.observe(el);
}

export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

// Base class: marks the element as "not content" so Starlight's Markdown
// spacing rules leave its children alone, and renders once.
export abstract class Visual extends HTMLElement {
  private done = false;
  connectedCallback() {
    if (this.done) return;
    this.done = true;
    this.classList.add('not-content', 'pc-visual');
    this.render();
  }
  abstract render(): void;
}

export function define(name: string, cls: CustomElementConstructor) {
  if (!customElements.get(name)) customElements.define(name, cls);
}

export function icon(name: string, cls = 'pc-icon') {
  const el = document.createElementNS(SVGNS, 'svg');
  el.setAttribute('viewBox', '0 0 24 24');
  el.setAttribute('class', cls);
  el.setAttribute('aria-hidden', 'true');
  el.innerHTML = ICONS[name] ?? ICONS.box;
  return el;
}
export const iconMarkup = (name: string) => ICONS[name] ?? ICONS.box;
