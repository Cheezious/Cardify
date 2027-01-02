// Keeps the page itself cached so the home screen app opens without the network.
// Songs live in IndexedDB and are not touched by this worker.
'use strict';
const CACHE = 'cardify-web-v0.2.16';
const SHELL = ['./', 'index.html', 'style.css?v=0.2.16', 'app.js?v=0.2.16', 'tags.js?v=0.2.16', 'card.js?v=0.2.16', 'manifest.webmanifest', 'icon-192.png', 'icon-256.png', 'icon-512.png'];

self.addEventListener('install', (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL)).then(() => self.skipWaiting()));
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key)))).then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== location.origin) return;
  event.respondWith(
    caches.match(request).then((hit) => {
      if (hit) return hit;
      return fetch(request).then((res) => {
        if (res && res.ok && res.type === 'basic') {
          const copy = res.clone();
          caches.open(CACHE).then((cache) => cache.put(request, copy));
        }
        return res;
      }).catch(() => caches.match('index.html'));
    })
  );
});
