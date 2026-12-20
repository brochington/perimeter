// RELEASE and FILES are injected by scripts/build-web.py.
const prefix = "perimeter-" + self.registration.scope + "-";
const cacheName = prefix + RELEASE;
const base = self.registration.scope;
const urls = FILES.map(path => new URL(path, base).href);

self.addEventListener("install", event => {
    event.waitUntil(caches.open(cacheName).then(cache => cache.addAll(urls)));
});

// Let existing clients finish with the previous bundle before activation.
self.addEventListener("activate", event => {
    event.waitUntil((async () => {
        const keys = await caches.keys();
        await Promise.all(keys.filter(key => key.startsWith(prefix) && key !== cacheName)
            .map(key => caches.delete(key)));
        await self.clients.claim();
    })());
});

self.addEventListener("fetch", event => {
    if (event.request.method !== "GET") return;
    const url = new URL(event.request.url);
    url.search = "";
    if (url.href === base) url.pathname += "index.html";
    if (!urls.includes(url.href)) return;
    event.respondWith((async () => {
        const cache = await caches.open(cacheName);
        return await cache.match(url.href) || fetch(event.request);
    })());
});

self.addEventListener("message", event => {
    if (event.data !== "check-cache") return;
    event.waitUntil((async () => {
        const cache = await caches.open(cacheName);
        const keys = new Set((await cache.keys()).map(request => request.url));
        event.source.postMessage({type: "cache-status", ready: urls.every(url => keys.has(url))});
    })());
});
