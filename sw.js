// Guarda el juego en el aparato: después de abrirlo una vez, también abre sin internet.
// La página se pide siempre a la red (así llega la versión nueva); lo demás lleva su versión en el nombre.
const CAJA = 'travesia-84b22b8164';
const COSAS = ['./', 'mq_js_bundle.js?v=84b22b8164', 'pulso_travesia.wasm?v=84b22b8164', 'manifest.webmanifest', 'icono-180.png', 'icono-192.png'];
self.addEventListener('install', e => {
  e.waitUntil(caches.open(CAJA).then(c => c.addAll(COSAS)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', e => {
  e.waitUntil(caches.keys()
    .then(all => Promise.all(all.filter(k => k.startsWith('travesia-') && k !== CAJA).map(k => caches.delete(k))))
    .then(() => self.clients.claim()));
});
self.addEventListener('fetch', e => {
  const u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin) return;
  if (e.request.mode === 'navigate') {
    e.respondWith(fetch(e.request).catch(() => caches.match('./')));
  } else {
    e.respondWith(caches.match(e.request).then(r => r || fetch(e.request)));
  }
});
