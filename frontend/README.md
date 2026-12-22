# Relay — task management frontend

With the Rust API running on 127.0.0.1:8080 in development mode, run `npm ci` and `npm run dev` here using Node 22 or newer. Open http://localhost:5173.

Vite proxies /api/* to the Rust server, stripping /api. Override API_TARGET in .env.local to change the upstream. A standalone static deployment requires the same reverse proxy. Run `npm run build` for a type-checked production build. The development email and seed buttons only appear in the dev server.

Use the accounts documented in ../backend/README.md. Initialize accounts once if needed. Continue with email and password, then load the latest matching email and verify. The JWT stays in memory until sign-out or page reload.

Start with an empty task list. Create five tasks, select three, choose James Bond and assign. Sign out and verify as James. Enter a title to try creating a task and confirm HTTP 403. Refresh the list within 60 seconds to see the cache hit. The app displays the tasks and cache metadata returned by the API.
