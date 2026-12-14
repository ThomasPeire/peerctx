// Expressive Code options in their own file, so the <Code> component can use them.
import { defineEcConfig } from '@astrojs/starlight/expressive-code';

export default defineEcConfig({
  themes: ['github-dark', 'github-light'],
  themeCssSelector: (theme) => `[data-theme='${theme.type}']`,
  // A plain block with a copy button: no editor tabs or terminal window.
  defaultProps: { frame: 'code' },
  styleOverrides: {
    borderRadius: '0.5rem',
    borderColor: 'var(--pc-line)',
    codeFontFamily: 'var(--sl-font-mono)',
    codeFontSize: '0.84rem',
    frames: { shadowColor: 'transparent', editorTabBarBackground: 'var(--pc-card-2)', terminalTitlebarBackground: 'var(--pc-card-2)' },
  },
});
