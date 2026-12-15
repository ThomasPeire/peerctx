export const REPO_URL = 'https://github.com/ThomasPeire/peerctx';

// A path under the site's base, including when deployed at the root.
export const withBase = (path: string) => `${import.meta.env.BASE_URL.replace(/\/$/, '')}${path}`;
