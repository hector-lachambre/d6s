// Next applies basePath to Link. Public files and fetch requests need it explicitly.
export const asset = (path: string) => (process.env.NEXT_PUBLIC_BASE_PATH || '') + '/' + path;
export const doc = (path = '') => path ? '/docs/' + path + '/' : '/docs/';
export const siteUrl = 'https://hector-lachambre.github.io/d6s/';
export const repo = 'https://github.com/hector-lachambre/d6s';
