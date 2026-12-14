// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLinksValidator from 'starlight-links-validator';

export default defineConfig({
  site: 'https://thomaspeire.github.io',
  base: '/peerctx',
  integrations: [
    starlight({
      title: 'peerctx',
      description:
        'One source of context for your coding agents: global, per machine, per engagement and per project.',
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/ThomasPeire/peerctx' }],
      editLink: { baseUrl: 'https://github.com/ThomasPeire/peerctx/edit/main/site/' },
      // A broken internal link fails the build.
      plugins: [starlightLinksValidator()],
      sidebar: [
        { label: 'Start', items: ['getting-started', 'concepts'] },
        { label: 'Filling it', items: ['interview', 'code-style', 'scopes'] },
        { label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
        { label: 'Reference', items: [{ autogenerate: { directory: 'reference' } }] },
        { label: 'More', items: ['comparison'] },
      ],
    }),
  ],
});
