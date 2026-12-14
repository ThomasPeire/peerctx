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
      logo: { src: './src/assets/peer.svg', alt: '' },
      favicon: '/favicon.svg',
      editLink: { baseUrl: 'https://github.com/ThomasPeire/peerctx/edit/main/site/' },
      customCss: [
        '@fontsource-variable/inter/wght.css',
        '@fontsource-variable/jetbrains-mono/wght.css',
        './src/styles/theme.css',
        './src/styles/visuals.css',
      ],
      components: {
        Head: './src/components/Head.astro',
        Header: './src/components/Header.astro',
        Sidebar: './src/components/Sidebar.astro',
        PageTitle: './src/components/PageTitle.astro',
        Footer: './src/components/Footer.astro',
        ThemeProvider: './src/components/ThemeProvider.astro',
        ThemeSelect: './src/components/ThemeSelect.astro',
      },
      tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 },
      // A broken internal link fails the build.
      plugins: [starlightLinksValidator()],
      // Top-level groups are the tabs in the header; their groups the sections in the sidebar.
      sidebar: [
        {
          label: 'Learn',
          items: [
            { label: 'Start', items: ['getting-started', 'concepts'] },
            { label: 'Filling it', items: ['interview', 'code-style', 'scopes'] },
            { label: 'More', items: ['comparison'] },
          ],
        },
        { label: 'Guides', items: [{ label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] }] },
        { label: 'Reference', items: [{ label: 'Reference', items: [{ autogenerate: { directory: 'reference' } }] }] },
      ],
    }),
  ],
});
