# Unicon documentation

The source of [unicon.rocks](https://unicon.rocks), built with [Blume](https://useblume.dev). It needs Node.js 22.19 or newer.

From this directory, install the dependencies:

```bash
npm install
```

Then start the development server, and open <http://localhost:4321>:

```bash
npm run dev
```

To check the links, run `npm run validate`. To try the production build, run `npm run build`, then `npm run preview`.

## Writing

Pages are in `content`. The Laravel Rust pages are in `content/rust`, and the others are about Laravel PHP. Folders in parentheses group pages in the sidebar without changing their URLs, and the `meta.ts` files name and order the groups.

## Deploying to Laravel Cloud

The site is static. Create the application with these settings:

| Setting | Value |
| --- | --- |
| Root directory | `docs` |
| Serving | Static website, from `dist` |
| Build commands | `npm ci`<br>`npm run build` |
| Node.js version | 24 |

The site needs no environment variables. Its address is set in `blume.config.ts`.
