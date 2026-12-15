// The top-level sidebar groups are the tabs in the header. The sidebar only
// shows the entries of the tab that holds the current page.
import type { StarlightRouteData } from '@astrojs/starlight/route-data';

type Entry = StarlightRouteData['sidebar'][number];

const hasCurrent = (e: Entry): boolean =>
  e.type === 'link' ? e.isCurrent : e.entries.some(hasCurrent);

const firstHref = (e: Entry): string | undefined => {
  if (e.type === 'link') return e.href;
  for (const c of e.entries) {
    const h = firstHref(c);
    if (h) return h;
  }
};

// Tab icons by group label; names come from src/visuals/icons.ts.
const ICON: Record<string, string> = { 'Start here': 'play', 'Everyday tasks': 'route', 'How it works': 'layers', 'Help & reference': 'book' };

export function tabs(sidebar: Entry[]) {
  return sidebar
    .filter((e) => e.type === 'group')
    .map((g) => ({ label: g.label, href: firstHref(g) ?? '/', icon: ICON[g.label] ?? 'file', current: hasCurrent(g), group: g }));
}

export function currentTab(sidebar: Entry[]) {
  return tabs(sidebar).find((t) => t.current);
}

// Labels of the groups that lead to the current page, e.g. ['Learn', 'Start'].
export function trail(sidebar: Entry[]): string[] {
  for (const e of sidebar) {
    if (e.type !== 'group') continue;
    if (e.entries.some((c) => c.type === 'link' && c.isCurrent)) return [e.label];
    const rest = trail(e.entries);
    if (rest.length) return [e.label, ...rest];
  }
  return [];
}
