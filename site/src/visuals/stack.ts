// <pc-stack>: the layers of context as an exploded isometric stack, from the
// global context at the bottom to the team's committed file at the top: the
// higher, the more specific, and the more specific one wins.
// Hover or focus a layer to fan the stack open and see what it holds; click
// to pin it. A packet runs up the stack the way a session reads it.
import { Visual, s, h, icon, reducedMotion, define } from './util';
import { withBase } from '../components/repo';

type Layer = { title: string; sub: string; color: string; href: string; items: string[] };

const LAYERS: Layer[] = [
  {
    title: 'Global',
    sub: 'who you are, how to work with you',
    color: 'var(--pc-global)',
    href: '/concepts/#layers',
    items: ['context/10-about-me.md', 'context/20-working-with-me.md', '→ ~/.claude/CLAUDE.md', '→ ~/.codex/AGENTS.md', '→ ~/.gemini/AGENTS.md'],
  },
  {
    title: 'Machine',
    sub: 'this computer only',
    color: 'var(--pc-machine)',
    href: '/concepts/#layers',
    items: ['machines/work-laptop.toml', 'machines/work-laptop.md', 'engagements = ["acme"]', 'agents = ["claude", "codex"]'],
  },
  {
    title: 'Engagement',
    sub: 'who you work for, and what they may see',
    color: 'var(--pc-engagement)',
    href: '/concepts/#sensitivity-and-engagements',
    items: ['engagements/acme/engagement.toml', 'disclosure = "professional"', 'engagements/acme/context.md'],
  },
  {
    title: 'Stack',
    sub: 'code style per language',
    color: 'var(--pc-stack)',
    href: '/code-style/',
    items: ['stacks/dotnet/principles.md', 'stacks/dotnet/choices.toml', '→ .editorconfig'],
  },
  {
    title: 'Folder scope',
    sub: 'a product with its repos',
    color: 'var(--pc-folder)',
    href: '/scopes/',
    items: ['scopes/shop/context.md', '→ ~/repos/acme/shop/AGENTS.md', '→ ~/repos/acme/shop/CLAUDE.md'],
  },
  {
    title: 'Repo scope',
    sub: 'matched on its Git remote',
    color: 'var(--pc-repo)',
    href: '/scopes/#where-peerctx-writes',
    items: ['remotes = ["*/shop-orders.git"]', '→ .claude/rules/peerctx.md', '→ AGENTS.override.md', '→ .agents/rules/peerctx.md'],
  },
  {
    title: 'Team',
    sub: 'the committed file wins',
    color: 'var(--pc-team)',
    href: '/scopes/#personal-or-team',
    items: ['AGENTS.md', 'CLAUDE.md', 'peerctx scope export'],
  },
];

export class PcStack extends Visual {
  private activeIdx: number | null = null;
  private pinnedIdx: number | null = null;
  private hoverTimer: number | undefined;
  private leaveTimer: number | undefined;
  private drawer!: HTMLDivElement;
  private svgEl!: SVGSVGElement;
  private slabs: SVGGElement[] = [];
  private onDocClick = (e: Event) => {
    if (this.pinnedIdx != null && !this.contains(e.target as Node)) this.unpin();
  };
  private onKeyDown = (e: KeyboardEvent) => {
    if (e.key === 'Escape' && this.pinnedIdx != null) this.unpin();
  };

  render() {
    const W = 300, H = 150, T = 16, GAP = 56, CX = 190;
    const top0 = 470; // centre of the bottom slab's top face
    const svg = s('svg', { viewBox: '0 0 640 560', class: 'pc-stack-svg', role: 'group', 'aria-label': 'The layers of context, from global to team' }) as SVGSVGElement;
    this.svgEl = svg;

    svg.append(
      s('defs', {},
        s('pattern', { id: 'pc-stack-grid', width: 12, height: 12, patternUnits: 'userSpaceOnUse', patternTransform: 'matrix(1 .5 -1 .5 0 0)' },
          s('path', { d: 'M12 0H0V12', fill: 'none', stroke: 'currentColor', 'stroke-opacity': '.10', 'stroke-width': 1 }))),
    );

    // The spine the packet travels along.
    const yTop = top0 - (LAYERS.length - 1) * GAP;
    svg.append(s('line', { x1: CX, y1: top0 + 40, x2: CX, y2: yTop - 30, class: 'pc-stack-spine' }));

    LAYERS.forEach((L, i) => {
      const y = top0 - i * GAP;
      const g = s('g', {
        class: 'pc-stack-layer',
        tabindex: 0,
        role: 'button',
        'aria-expanded': 'false',
        'aria-label': `${L.title}: ${L.sub}`,
        style: `--c:${L.color}; --i:${i}`,
      }) as SVGGElement;

      const pTop = `${CX},${y - H / 2} ${CX + W / 2},${y} ${CX},${y + H / 2} ${CX - W / 2},${y}`;
      const pLeft = `${CX - W / 2},${y} ${CX},${y + H / 2} ${CX},${y + H / 2 + T} ${CX - W / 2},${y + T}`;
      const pRight = `${CX + W / 2},${y} ${CX},${y + H / 2} ${CX},${y + H / 2 + T} ${CX + W / 2},${y + T}`;

      // One dot per file on the top face, shown when the layer fans open.
      const dots = s('g', { class: 'pc-stack-nodes', 'aria-hidden': 'true' });
      const count = Math.min(L.items.length, 6);
      for (let d = 0; d < count; d++) {
        const col = count <= 3 ? d - (count - 1) / 2 : (d % 3) - 1;
        const row = count <= 3 ? 0 : Math.floor(d / 3) - 0.5;
        dots.append(s('circle', { cx: CX + col * 38 - row * 24, cy: y + col * 19 + row * 18, r: 4.5, class: 'pc-stack-node' }));
      }

      const lx = CX + W / 2 + 22;
      const lift = s('g', { class: 'pc-stack-lift' },
        s('polygon', { points: pLeft, class: 'pc-stack-side l' }),
        s('polygon', { points: pRight, class: 'pc-stack-side r' }),
        s('polygon', { points: pTop, class: 'pc-stack-top' }),
        s('polygon', { points: pTop, class: 'pc-stack-grid', fill: 'url(#pc-stack-grid)' }),
        dots,
        s('path', { d: `M${CX + W / 2 - 4} ${y + 2} H${lx - 6}`, class: 'pc-stack-leader' }),
        s('circle', { cx: CX + W / 2 - 4, cy: y + 2, r: 3, class: 'pc-stack-dot' }),
        s('text', { x: lx, y: y - 2, class: 'pc-stack-title' }, L.title),
        s('text', { x: lx, y: y + 15, class: 'pc-stack-sub' }, L.sub),
      );
      g.append(s('g', { class: 'pc-stack-scroll', style: `--i:${i}` }, lift));

      const togglePin = (e: Event) => {
        e.stopPropagation();
        clearTimeout(this.hoverTimer);
        clearTimeout(this.leaveTimer);
        if (this.pinnedIdx === i) this.unpin();
        else {
          this.pinnedIdx = i;
          this.setActive(i);
        }
      };
      g.addEventListener('click', togglePin);
      g.addEventListener('keydown', (e: Event) => {
        const key = (e as KeyboardEvent).key;
        if (key === 'Enter' || key === ' ') {
          e.preventDefault();
          togglePin(e);
        }
      });
      g.addEventListener('pointerenter', () => {
        clearTimeout(this.leaveTimer);
        if (this.pinnedIdx != null) return;
        clearTimeout(this.hoverTimer);
        // Opening from idle is instant; switching between slabs waits a moment,
        // so moving down to the drawer keeps the hovered layer open.
        if (this.activeIdx == null) this.setActive(i);
        else if (this.activeIdx !== i) {
          this.hoverTimer = window.setTimeout(() => {
            if (this.pinnedIdx == null) this.setActive(i);
          }, 170);
        }
      });
      g.addEventListener('focus', () => {
        if (this.pinnedIdx == null) this.setActive(i);
      });
      this.slabs.push(g);
    });

    // Seen from above, a higher slab is closer to the viewer: draw it last.
    this.slabs.forEach((g) => svg.append(g));

    const packet = s('g', { class: 'pc-stack-packet' }, s('circle', { r: 9, class: 'pc-stack-ring' }), s('circle', { r: 4.5, class: 'pc-stack-core' }));
    svg.append(packet);

    this.drawer = h('div', { class: 'pc-stack-drawer', 'aria-live': 'polite' });
    this.drawer.addEventListener('pointerenter', () => {
      clearTimeout(this.hoverTimer);
      clearTimeout(this.leaveTimer);
    });
    this.renderDrawer(null);

    const container = h('div', { class: 'pc-stack' }, svg, this.drawer);
    container.addEventListener('pointerleave', () => {
      clearTimeout(this.hoverTimer);
      if (this.pinnedIdx != null) return;
      clearTimeout(this.leaveTimer);
      this.leaveTimer = window.setTimeout(() => {
        if (this.pinnedIdx == null) this.setActive(null);
      }, 220);
    });
    this.append(container);
    document.addEventListener('click', this.onDocClick);
    document.addEventListener('keydown', this.onKeyDown);

    if (reducedMotion()) {
      this.classList.add('in');
      packet.setAttribute('transform', `translate(${CX} ${yTop})`);
      return;
    }
    requestAnimationFrame(() => this.classList.add('in'));

    // Packet: bottom to top in a loop; the slab it passes lights up.
    const yStart = top0 + 30, yEnd = yTop - 20, period = 4200;
    const t0 = performance.now() + 1600;
    const tick = (t: number) => {
      if (!this.isConnected) return;
      const p = ((t - t0) % period) / period;
      if (t >= t0 && this.activeIdx == null) {
        const e = p < 0.85 ? p / 0.85 : 1;
        const y = yStart + (yEnd - yStart) * (1 - Math.pow(1 - e, 1.6));
        packet.setAttribute('transform', `translate(${CX} ${y})`);
        packet.style.opacity = p < 0.85 ? '1' : String(1 - (p - 0.85) / 0.15);
        this.slabs.forEach((g, i) => g.classList.toggle('pulse', Math.abs(y - (top0 - i * GAP)) < 18 && p < 0.85));
      } else {
        packet.style.opacity = '0';
        this.slabs.forEach((g) => g.classList.remove('pulse'));
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }

  disconnectedCallback() {
    clearTimeout(this.hoverTimer);
    clearTimeout(this.leaveTimer);
    document.removeEventListener('click', this.onDocClick);
    document.removeEventListener('keydown', this.onKeyDown);
  }

  private unpin() {
    this.pinnedIdx = null;
    this.setActive(null);
  }

  private setActive(idx: number | null) {
    const changed = this.activeIdx !== idx;
    this.activeIdx = idx;
    this.svgEl.classList.toggle('open', idx != null);
    this.slabs.forEach((g, i) => {
      g.classList.toggle('active', idx === i);
      g.classList.toggle('pinned', this.pinnedIdx === i);
      g.classList.toggle('above', idx != null && i > idx);
      g.classList.toggle('below', idx != null && i < idx);
      g.setAttribute('aria-expanded', String(idx === i));
    });
    if (changed || this.pinnedIdx === idx) this.renderDrawer(idx);
  }

  private renderDrawer(idx: number | null) {
    if (idx == null) {
      this.drawer.classList.remove('active', 'pinned');
      this.drawer.replaceChildren(h('span', { class: 'pc-stack-drawer-hint' }, 'Select a layer to see its files'));
      return;
    }
    const L = LAYERS[idx];
    const pinned = this.pinnedIdx === idx;
    this.drawer.classList.add('active');
    this.drawer.classList.toggle('pinned', pinned);
    this.drawer.style.setProperty('--c', L.color);
    this.drawer.replaceChildren(
      h('div', { class: 'pc-stack-drawer-head' },
        h('span', { class: 'pc-dot' }),
        h('strong', {}, L.title),
        !pinned && h('span', { class: 'pc-stack-drawer-tip' }, 'click to pin'),
        h('a', { class: 'pc-stack-drawer-go', href: withBase(L.href) }, 'Read more', icon('arrow')),
        pinned && h('button', {
          class: 'pc-stack-drawer-close',
          type: 'button',
          title: 'Close (Esc)',
          'aria-label': 'Close',
          onclick: (e: Event) => {
            e.stopPropagation();
            this.unpin();
          },
        }, icon('close')),
      ),
      h('div', { class: 'pc-stack-drawer-items' }, L.items.map((it) => h('code', { class: 'pc-stack-chip' }, it))),
    );
  }
}

define('pc-stack', PcStack);
