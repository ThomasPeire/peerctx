export const REPO_URL = 'https://github.com/ThomasPeire/peerctx';

// A path under the site's base, e.g. withBase('/concepts/') → '/peerctx/concepts/'.
export const withBase = (path: string) => `${import.meta.env.BASE_URL.replace(/\/$/, '')}${path}`;
