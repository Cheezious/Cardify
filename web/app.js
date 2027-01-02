// Cardify for the web: plays the songs from a card you pick once, kept in this app's own
// storage on the device (IndexedDB for the songs and covers, localStorage for the card's
// cardify.txt and the player's settings). The UI is laid out for a phone held in one hand.
'use strict';

const VERSION = '0.2.16';
const AUDIO_EXT = ['mp3', 'm4a', 'wav', 'flac', 'ogg'];
const IMG_EXT = ['jpg', 'jpeg', 'png', 'webp', 'gif'];
const LS = {
  card: 'cardify-web:card', root: 'cardify-web:root', speed: 'cardify-web:speed', volume: 'cardify-web:volume',
  shuffle: 'cardify-web:shuffle', repeat: 'cardify-web:repeat',
};
const IS_IOS = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
const TILE_COLORS = ['#1ed760', '#5082dc', '#965ad2', '#eb783c', '#dc3c3c', '#28aabe', '#ebc828', '#c84696'];

const ICONS = {
  play: '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z" fill="currentColor"/></svg>',
  pause: '<svg viewBox="0 0 24 24"><rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"/><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"/></svg>',
  prev: '<svg viewBox="0 0 24 24"><path d="M19 5v14l-9-7z" fill="currentColor"/><rect x="5" y="5" width="2.5" height="14" rx="1" fill="currentColor"/></svg>',
  next: '<svg viewBox="0 0 24 24"><path d="M5 5v14l9-7z" fill="currentColor"/><rect x="16.5" y="5" width="2.5" height="14" rx="1" fill="currentColor"/></svg>',
  shuffle: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 3h5v5"/><path d="M4 20 21 3"/><path d="M21 16v5h-5"/><path d="M15 15l6 6"/><path d="M4 4l5 5"/></svg>',
  repeat: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 2l4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/><path d="M12 9.5v5"/><path d="M12 9.5l-1.2 1.2"/></svg>',
  heart: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M12 20.5S5.2 16.3 3 12.1A5.1 5.1 0 0 1 12 6.6a5.1 5.1 0 0 1 9 5.5c-2.2 4.2-9 8.4-9 8.4z"/></svg>',
  heartFill: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 20.5S5.2 16.3 3 12.1A5.1 5.1 0 0 1 12 6.6a5.1 5.1 0 0 1 9 5.5c-2.2 4.2-9 8.4-9 8.4z"/></svg>',
  gear: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><circle cx="12" cy="12" r="3.2"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/></svg>',
  dots: '<svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="1.8" fill="currentColor"/><circle cx="12" cy="12" r="1.8" fill="currentColor"/><circle cx="19" cy="12" r="1.8" fill="currentColor"/></svg>',
  back: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 5l-7 7 7 7"/></svg>',
  close: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  plus: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>',
  download: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/></svg>',
  trash: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16"/><path d="M9 7V4h6v3"/><path d="M6 7l1 13h10l1-13"/><path d="M10 11v6M14 11v6"/></svg>',
};

function $(id) { return document.getElementById(id); }

function el(tag, attrs, ...kids) {
  const n = document.createElement(tag);
  if (attrs) {
    for (const [k, v] of Object.entries(attrs)) {
      if (v === undefined || v === null || v === false) continue;
      if (k === 'class') n.className = v;
      else if (k === 'text') n.textContent = v;
      else if (k === 'html') n.innerHTML = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else if (k === 'style') n.style.cssText = v;
      else n.setAttribute(k, v === true ? '' : v);
    }
  }
  for (const kid of kids.flat()) {
    if (kid === null || kid === undefined || kid === false) continue;
    n.appendChild(typeof kid === 'string' || typeof kid === 'number' ? document.createTextNode(String(kid)) : kid);
  }
  return n;
}

function clampSpeed(v) { return Math.min(5, Math.max(0.25, isFinite(v) ? v : 1)); }
function clamp01(v) { return Math.min(1, Math.max(0, isFinite(v) ? v : 0.8)); }
function num(text, fallback) { const v = parseFloat(text); return isFinite(v) ? v : fallback; }
function speedText(s) { return String(Number(clampSpeed(s).toFixed(3))) + 'x'; }
function clock(s) { const v = Math.max(0, Math.floor(s || 0)); return Math.floor(v / 60) + ':' + String(v % 60).padStart(2, '0'); }
function short(text, n) { text = String(text || ''); return text.length > n ? text.slice(0, n - 1).trimEnd() + '...' : text; }
function cleanName(text) { return String(text || '').replace(/[\t\r\n]/g, ' ').trim(); }
function fmtBytes(n) { if (n >= 1073741824) return (n / 1073741824).toFixed(1) + ' GB'; if (n >= 1048576) return (n / 1048576).toFixed(1) + ' MB'; return Math.max(1, Math.round(n / 1024)) + ' KB'; }
function fnv1a(bytes) { let h = 0x811c9dc5; for (let i = 0; i < bytes.length; i++) { h ^= bytes[i]; h = Math.imul(h, 0x01000193) >>> 0; } return h >>> 0; }
function leadingDigits(stem) { const m = /^\d+/.exec(stem || ''); return m ? parseInt(m[0], 10) : 0; }
function natural(a, b) { return String(a).localeCompare(String(b), undefined, { numeric: true, sensitivity: 'base' }); }
function extOf(name) { const i = String(name).lastIndexOf('.'); return i >= 0 ? String(name).slice(i + 1).toLowerCase() : ''; }

const S = {
  tracks: [], byKey: new Map(), coverUrls: new Map(),
  card: null, root: '',
  tab: 'songs', page: null, search: '',
  queue: [], qi: -1, current: null, resume: null, playing: false, dragging: false,
  speed: 1, volume: 0.8, shuffle: false, repeat: false,
  audioUrl: null,
};
let db = null;
let importing = false;
let installPrompt = null;

window.addEventListener('beforeinstallprompt', (e) => {
  e.preventDefault();
  installPrompt = e;
});

// ---- storage ----

function openDb() {
  return new Promise((res, rej) => {
    const r = indexedDB.open('cardify-web', 1);
    r.onupgradeneeded = () => {
      const d = r.result;
      if (!d.objectStoreNames.contains('tracks')) d.createObjectStore('tracks', { keyPath: 'id' });
      if (!d.objectStoreNames.contains('covers')) d.createObjectStore('covers');
    };
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}
function store(name, mode) { return db.transaction(name, mode).objectStore(name); }
function req(r) { return new Promise((res, rej) => { r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); }); }
function put(name, val, key) { const os = store(name, 'readwrite'); return req(key === undefined ? os.put(val) : os.put(val, key)); }

async function loadCovers() {
  const os = store('covers', 'readonly');
  const keys = await req(os.getAllKeys());
  const vals = await req(os.getAll());
  for (let i = 0; i < keys.length; i++) S.coverUrls.set(keys[i], URL.createObjectURL(vals[i]));
}

async function loadTracks() {
  const all = await req(store('tracks', 'readonly').getAll());
  all.sort((a, b) => natural(a.key, b.key));
  for (const t of all) t.coverUrl = (t.coverRef && S.coverUrls.get(t.coverRef)) || '';
  S.tracks = all;
  S.byKey = new Map(all.map(t => [t.key, t]));
}

function persistCard() {
  try { localStorage.setItem(LS.card, S.card.text()); } catch (e) {}
}

// ---- import ----

async function importPicked(list) {
  if (importing) return;
  const files = [...(list || [])];
  if (!files.length) return;
  const cardFile = files.find(f => (f.name || '').toLowerCase() === 'cardify.txt');
  const withPath = files.find(f => f.webkitRelativePath);
  const root = withPath ? withPath.webkitRelativePath.split('/')[0] : '';
  const keyOf = (f) => {
    const rel = f.webkitRelativePath || '';
    return rel ? rel.split('/').slice(1).join('/') : (f.name || '');
  };
  const hidden = (k) => k.split('/').some(seg => seg.startsWith('.'));
  const replace = !!(root && S.root && root !== S.root && S.tracks.length);
  if (replace && !confirm(`"${root}" looks like a different card. Replace the music kept in this app with it?`)) return;
  importing = true;
  try {
    if (replace) await clearAll(true);
    if (root) { S.root = root; localStorage.setItem(LS.root, root); }
    if (cardFile) {
      const parsed = new CardStore(await cardFile.text());
      if (parsed.sections.length) { S.card = parsed; persistCard(); }
    }
    const folderCovers = new Map();
    for (const f of files) {
      const name = (f.name || '').toLowerCase();
      if (!IMG_EXT.includes(extOf(name)) || !/^(cover|folder|front)\./.test(name)) continue;
      const k = keyOf(f);
      if (hidden(k)) continue;
      const dir = k.includes('/') ? k.slice(0, k.lastIndexOf('/')) : '';
      if (folderCovers.has(dir)) continue;
      folderCovers.set(dir, f);
      const ref = 'f:' + dir;
      if (!S.coverUrls.has(ref)) {
        await put('covers', f, ref);
        S.coverUrls.set(ref, URL.createObjectURL(f));
      }
    }
    const audioFiles = files.filter(f => { const k = keyOf(f); return !hidden(k) && AUDIO_EXT.includes(extOf(k)); });
    const known = S.card.knownKeys();
    const used = new Set();
    for (let n = 0; n < audioFiles.length; n++) {
      const f = audioFiles[n];
      const picked = keyOf(f);
      let key = picked;
      if (!picked.includes('/')) {
        const hits = [...known].filter(c => c === picked || c.endsWith('/' + picked));
        if (hits.length === 1 && !used.has(hits[0]) && !S.byKey.has(hits[0])) key = hits[0];
      }
      used.add(key);
      if (S.byKey.has(key) || S.byKey.has(picked)) continue;
      if (n % 4 === 0) toast(`Adding ${n + 1} of ${audioFiles.length} songs...`, true);
      const tags = await TAGS.read(f);
      const dir = key.includes('/') ? key.slice(0, key.lastIndexOf('/')) : '';
      const folder = dir ? dir.split('/').pop() : (S.root || 'Card');
      const stem = (picked.split('/').pop() || f.name || '').replace(/\.[^.]+$/, '');
      let coverRef = '';
      if (tags.cover) {
        try {
          const buf = await tags.cover.arrayBuffer();
          const ref = 'h:' + fnv1a(new Uint8Array(buf)).toString(16) + ':' + buf.byteLength;
          if (!S.coverUrls.has(ref)) {
            await put('covers', new Blob([buf], { type: tags.cover.type || 'image/jpeg' }), ref);
            S.coverUrls.set(ref, URL.createObjectURL(new Blob([buf], { type: tags.cover.type || 'image/jpeg' })));
          }
          coverRef = ref;
        } catch (e) { coverRef = ''; }
      }
      if (!coverRef && folderCovers.has(dir)) coverRef = 'f:' + dir;
      const rec = {
        id: key, key,
        title: tags.title || stem,
        artist: tags.artist || '',
        album: tags.album || folder,
        albumArtist: tags.albumArtist || '',
        dir, folder,
        track: tags.track || leadingDigits(stem),
        blob: f, size: f.size || 0, type: f.type || '',
        coverRef, added: Date.now(), duration: 0,
      };
      await put('tracks', rec);
    }
    await loadTracks();
    if (S.resume && !S.byKey.has(S.resume.key)) S.resume = null;
    if (S.current && !S.byKey.has(S.current)) stopAudio();
    if (!S.current && !S.resume) restoreLast();
    $('pspeed').textContent = speedText(S.speed);
    S.page = null;
    if (!S.tracks.length) S.tab = 'songs';
    render();
    if (replace) toast(`Opened ${root}`);
    else if (S.tracks.length) toast(`${S.tracks.length} song${S.tracks.length === 1 ? '' : 's'} on this device`);
  } catch (e) {
    toast('Something went wrong reading those files.');
  } finally {
    importing = false;
  }
}

async function clearAll(silent) {
  try { await req(store('tracks', 'readwrite').clear()); await req(store('covers', 'readwrite').clear()); } catch (e) {}
  for (const url of S.coverUrls.values()) { try { URL.revokeObjectURL(url); } catch (e) {} }
  S.coverUrls = new Map();
  S.tracks = []; S.byKey = new Map();
  S.card = new CardStore(''); S.root = '';
  try { localStorage.removeItem(LS.card); localStorage.removeItem(LS.root); } catch (e) {}
  stopAudio();
  S.queue = []; S.qi = -1; S.resume = null; S.page = null;
  if (!silent) { render(); toast('Removed from this device'); }
}

function stopAudio() {
  const audio = $('audio');
  try { audio.pause(); } catch (e) {}
  audio.removeAttribute('src'); audio.load();
  if (S.audioUrl) { URL.revokeObjectURL(S.audioUrl); S.audioUrl = null; }
  S.current = null; S.playing = false;
}

// ---- lists ----

function searchList(list) {
  const q = S.search.trim().toLowerCase();
  if (!q) return list;
  return list.filter(t => [t.title, t.artist, t.album, t.key].some(x => (x || '').toLowerCase().includes(q)));
}
function trackSort(a, b) { return (a.track || 0) - (b.track || 0) || a.title.localeCompare(b.title) || a.key.localeCompare(b.key); }
function albumTracks(name) { const ts = S.tracks.filter(t => t.album === name); ts.sort(trackSort); return ts; }
function artistTracks(name) { return S.tracks.filter(t => t.artist === name || t.albumArtist === name); }
function playlistTracks(name) { return (S.card.playlists.get(name) || []).map(k => S.byKey.get(k)).filter(Boolean); }

function albums() {
  const map = new Map();
  for (const t of S.tracks) { if (!map.has(t.album)) map.set(t.album, []); map.get(t.album).push(t); }
  const out = [];
  for (const [name, tracks] of map) {
    tracks.sort(trackSort);
    const artists = [...new Set(tracks.map(t => t.artist).filter(Boolean))];
    const cover = tracks.find(t => t.coverUrl);
    out.push({ name, tracks, artist: artists.length === 1 ? artists[0] : artists.length ? 'Various artists' : 'Unknown artist', coverUrl: cover ? cover.coverUrl : '' });
  }
  out.sort((a, b) => a.name.localeCompare(b.name));
  return out;
}

function visibleList() {
  if (S.page) {
    if (S.page.kind === 'album') return searchList(albumTracks(S.page.name));
    if (S.page.kind === 'artist') return searchList(artistTracks(S.page.name));
    return searchList(playlistTracks(S.page.name));
  }
  if (S.tab === 'liked') return searchList(S.tracks.filter(t => S.card.liked.has(t.key)));
  if (S.tab === 'recent') {
    const out = [], seen = new Set();
    for (const k of S.card.recent) { const t = S.byKey.get(k); if (t && !seen.has(k)) { seen.add(k); out.push(t); } }
    return searchList(out);
  }
  if (S.tab === 'songs') return searchList(S.tracks);
  return [];
}

// ---- rendering ----

function initial(name) { const m = /[\p{L}\p{N}]/u.exec(name || ''); return m ? m[0].toUpperCase() : '\u266a'; }
function tileColor(name) {
  let h = 0x811c9dc5;
  for (const ch of String(name || '')) { h ^= ch.codePointAt(0); h = Math.imul(h, 0x01000193) >>> 0; }
  return TILE_COLORS[(h >>> 5) % TILE_COLORS.length];
}
function tileEl(name, w, h) {
  const size = Math.round(w > 60 ? w * 0.36 : w * 0.42);
  return el('span', { class: 'tile', text: initial(name), style: `width:${w}px;height:${h}px;font-size:${size}px;background:${tileColor(name)}` });
}
function coverEl(t, size) {
  if (t.coverUrl) return el('img', { class: 'cover', src: t.coverUrl, alt: '', loading: 'lazy', style: `width:${size}px;height:${size}px` });
  return tileEl(t.album || t.title, size, size);
}
function iconEl(name) { return el('span', { class: 'ic', html: ICONS[name] || '' }); }
function menuBtn(iconName, text, cls, fn) {
  return el('button', { class: 'sheetItem' + (cls ? ' ' + cls : ''), onclick: fn }, iconName ? iconEl(iconName) : el('span', { class: 'ic' }), el('span', { text }));
}
function pageHead(title) {
  return el('div', { class: 'pageHead' },
    el('button', { class: 'ico', 'aria-label': 'Back', html: ICONS.back, onclick: back }),
    el('h2', { text: title }));
}

function rowEl(t, list, i, numbers) {
  const current = S.current === t.key;
  const playing = current && !audioPaused();
  const play = el('button', {
    class: 'rowNum ico' + (current ? ' on' : ''), 'aria-label': playing ? 'Pause' : 'Play',
    html: ICONS[playing ? 'pause' : 'play'],
    onclick: (e) => { e.stopPropagation(); if (current) togglePlay(); else playFrom(list, i); },
  });
  const sub = [t.artist || 'Unknown artist'];
  if (t.album) sub.push(t.album);
  return el('div', { class: 'row' + (current ? ' current' : ''), onclick: () => playFrom(list, i) },
    numbers ? el('span', { class: 'rowNum', text: t.track ? String(t.track) : String(i + 1) }) : null,
    play,
    coverEl(t, 44),
    el('div', { class: 'rowText' }, el('div', { class: 'rowTitle', text: t.title }), el('div', { class: 'rowSub', text: sub.join(' \u00b7 ') })),
    el('button', { class: 'ico rowMore', 'aria-label': 'More', html: ICONS.dots, onclick: (e) => { e.stopPropagation(); openSongSheet(t); } }));
}

function rowsEl(list, numbers) {
  const box = el('div', { class: 'list' });
  list.forEach((t, i) => box.appendChild(rowEl(t, list, i, numbers)));
  return box;
}

function actionsEl(list, playlist) {
  const box = el('div', { class: 'actions' });
  box.appendChild(el('button', { class: 'pill primary', onclick: () => playList(list, false) }, iconEl('play'), 'Play'));
  box.appendChild(el('button', { class: 'pill', onclick: () => playList(list, true) }, iconEl('shuffle'), 'Shuffle'));
  if (playlist) {
    box.appendChild(el('button', { class: 'pill', onclick: () => renamePlaylistPrompt(playlist) }, 'Rename...'));
    box.appendChild(el('button', { class: 'pill danger', onclick: () => deletePlaylistConfirm(playlist) }, 'Delete'));
  }
  return box;
}

function render() {
  const has = S.tracks.length > 0;
  $('app').hidden = !has;
  $('welcome').hidden = has;
  if (!has) return;
  for (const b of document.querySelectorAll('#tabs button')) b.classList.toggle('on', S.page ? false : b.dataset.tab === S.tab);
  renderMain();
  updatePlayer();
}

function renderMain() {
  const main = $('main');
  const top = main.scrollTop;
  main.replaceChildren();
  const q = S.search.trim().toLowerCase();
  if (S.page) {
    if (S.page.kind === 'album') renderAlbum(main, S.page.name);
    else if (S.page.kind === 'artist') renderArtist(main, S.page.name);
    else renderPlaylist(main, S.page.name);
  } else if (S.tab === 'albums') {
    renderAlbums(main, q);
  } else if (S.tab === 'playlists') {
    renderPlaylists(main, q);
  } else {
    const list = visibleList();
    if (list.length) main.appendChild(rowsEl(list, false));
    else main.appendChild(el('div', { class: 'empty', text: S.tab === 'liked' ? 'Songs you like show up here.' : S.tab === 'recent' ? 'Songs you play show up here.' : 'No songs match.' }));
  }
  main.scrollTop = top;
}

function renderAlbums(main, q) {
  const list = albums().filter(a => !q || a.name.toLowerCase().includes(q) || a.artist.toLowerCase().includes(q));
  if (!list.length) { main.appendChild(el('div', { class: 'empty', text: 'No albums.' })); return; }
  const box = el('div', { class: 'list' });
  for (const a of list) {
    box.appendChild(el('div', { class: 'tileRow', onclick: () => openAlbum(a.name) },
      a.coverUrl ? el('img', { class: 'cover', src: a.coverUrl, alt: '' }) : tileEl(a.name, 52, 52),
      el('div', { class: 'tileRowText' },
        el('div', { class: 'tileRowTitle', text: a.name }),
        el('div', { class: 'tileRowSub', text: `${a.artist} \u00b7 ${a.tracks.length} song${a.tracks.length === 1 ? '' : 's'}` }))));
  }
  main.appendChild(box);
}

function renderAlbum(main, name) {
  const tracks = albumTracks(name);
  main.appendChild(pageHead('Album'));
  if (!tracks.length) { main.appendChild(el('div', { class: 'empty', text: 'This album is not on this device any more.' })); return; }
  const artists = [...new Set(tracks.map(t => t.artist).filter(Boolean))];
  const artist = artists.length === 1 ? artists[0] : artists.length ? 'Various artists' : 'Unknown artist';
  const cover = tracks.find(t => t.coverUrl);
  main.appendChild(el('div', { class: 'hero' },
    cover ? el('img', { class: 'cover', src: cover.coverUrl, alt: '' }) : tileEl(name, 112, 112),
    el('div', { class: 'heroText' },
      el('div', { class: 'heroKind', text: 'ALBUM' }),
      el('div', { class: 'heroTitle', text: name }),
      el('div', { class: 'heroSub', text: `${artist} \u00b7 ${tracks.length} song${tracks.length === 1 ? '' : 's'}` }))));
  main.appendChild(actionsEl(tracks, null));
  const shown = searchList(tracks);
  if (shown.length) main.appendChild(rowsEl(shown, true));
}

function renderArtist(main, name) {
  const tracks = artistTracks(name);
  main.appendChild(pageHead('Artist'));
  if (!tracks.length) { main.appendChild(el('div', { class: 'empty', text: 'No songs by this artist are on this device.' })); return; }
  main.appendChild(el('div', { class: 'hero' },
    tileEl(name, 112, 112),
    el('div', { class: 'heroText' },
      el('div', { class: 'heroKind', text: 'ARTIST' }),
      el('div', { class: 'heroTitle', text: name || 'Unknown artist' }),
      el('div', { class: 'heroSub', text: `${tracks.length} song${tracks.length === 1 ? '' : 's'}` }))));
  main.appendChild(actionsEl(tracks, null));
  const shown = searchList(tracks);
  if (shown.length) main.appendChild(rowsEl(shown, false));
}

function renderPlaylists(main, q) {
  const top = el('div', { class: 'actions' });
  top.appendChild(el('button', { class: 'pill primary', onclick: newPlaylistPrompt }, iconEl('plus'), 'New playlist'));
  main.appendChild(top);
  const names = S.card.playlistOrder.filter(n => S.card.playlists.has(n));
  const shown = names.filter(n => !q || n.toLowerCase().includes(q));
  if (!shown.length) { main.appendChild(el('div', { class: 'empty', text: names.length ? 'No playlist matches.' : 'Make a playlist, then add songs to it from a song\'s menu.' })); return; }
  const box = el('div', { class: 'list' });
  for (const name of shown) {
    const count = (S.card.playlists.get(name) || []).filter(k => S.byKey.has(k)).length;
    box.appendChild(el('div', { class: 'tileRow', onclick: () => openPlaylist(name) },
      tileEl(name, 52, 52),
      el('div', { class: 'tileRowText' },
        el('div', { class: 'tileRowTitle', text: name }),
        el('div', { class: 'tileRowSub', text: `${count} song${count === 1 ? '' : 's'}` }))));
  }
  main.appendChild(box);
}

function renderPlaylist(main, name) {
  if (!S.card.playlists.has(name)) { S.page = null; render(); return; }
  const keys = S.card.playlists.get(name);
  const tracks = playlistTracks(name);
  main.appendChild(pageHead('Playlist'));
  main.appendChild(el('div', { class: 'hero' },
    tileEl(name, 112, 112),
    el('div', { class: 'heroText' },
      el('div', { class: 'heroKind', text: 'PLAYLIST' }),
      el('div', { class: 'heroTitle', text: name }),
      el('div', { class: 'heroSub', text: `${tracks.length} song${tracks.length === 1 ? '' : 's'}` }))));
  main.appendChild(actionsEl(tracks.length ? searchList(tracks) : [], name));
  const shown = searchList(tracks);
  if (shown.length) main.appendChild(rowsEl(shown, false));
  else main.appendChild(el('div', { class: 'empty', text: keys.length ? 'None of these songs are on this device.' : 'Empty. Add songs from a song\'s menu.' }));
}

function openAlbum(name) { S.page = { kind: 'album', name }; render(); $('main').scrollTop = 0; }
function openArtist(name) { S.page = { kind: 'artist', name }; render(); $('main').scrollTop = 0; }
function openPlaylist(name) { S.page = { kind: 'playlist', name }; render(); $('main').scrollTop = 0; }
function back() { S.page = null; render(); $('main').scrollTop = 0; }

// ---- playing ----

function audioPaused() { return $('audio').paused; }

function nowTrack() {
  if (S.current) return S.byKey.get(S.current) || null;
  if (S.resume) return S.byKey.get(S.resume.key) || null;
  return null;
}

function rememberDuration(t) {
  const d = $('audio').duration;
  if (!isFinite(d) || d <= 0) return;
  if (Math.abs((t.duration || 0) - d) < 0.5) return;
  t.duration = d;
  put('tracks', t).catch(() => {});
}

function startTrack(t, at) {
  if (!t || !t.blob) return;
  const audio = $('audio');
  if (S.audioUrl) { URL.revokeObjectURL(S.audioUrl); S.audioUrl = null; }
  S.current = t.key;
  S.resume = null;
  S.dragging = false;
  S.audioUrl = URL.createObjectURL(t.blob);
  audio.src = S.audioUrl;
  audio.load();
  audio.playbackRate = S.speed;
  try { audio.volume = S.volume; } catch (e) {}
  const pending = at || 0;
  if (pending >= 1) {
    audio.addEventListener('loadedmetadata', () => {
      if (isFinite(audio.duration) && pending < audio.duration - 2) { try { audio.currentTime = pending; } catch (e) {} }
      drawProgress();
    }, { once: true });
  }
  S.card.setRecent(t.key);
  persistCard();
  saveLast();
  updatePlayer();
  const p = audio.play();
  if (p && p.catch) p.catch((e) => {
    if (e && e.name === 'AbortError') return;
    S.playing = false;
    updatePlayer();
    toast('Tap Play to start the song.');
  });
}

function playFrom(list, i) {
  if (i < 0 || i >= list.length) return;
  S.queue = list.map(t => t.key);
  S.qi = i;
  startTrack(list[i], 0);
}

function playList(list, shuffled) {
  if (!list.length) return;
  S.shuffle = !!shuffled;
  try { localStorage.setItem(LS.shuffle, S.shuffle ? '1' : ''); } catch (e) {}
  S.queue = list.map(t => t.key);
  S.qi = shuffled ? Math.floor(Math.random() * list.length) : 0;
  startTrack(list[S.qi], 0);
  updatePlayer();
}

function step(dir) {
  const n = S.queue.length;
  if (!n) return;
  let pos = S.qi < 0 ? 0 : S.qi;
  for (let tries = 0; tries < n; tries++) {
    if (S.shuffle && n > 1) pos = (pos + 1 + Math.floor(Math.random() * (n - 1))) % n;
    else pos = (pos + (dir < 0 ? -1 : 1) + n) % n;
    const t = S.byKey.get(S.queue[pos]);
    if (t) { S.qi = pos; startTrack(t, 0); return; }
  }
}

function togglePlay() {
  const audio = $('audio');
  if (S.current && audio.src) {
    if (audio.paused) { const p = audio.play(); if (p && p.catch) p.catch(() => {}); }
    else { audio.pause(); saveLast(); }
    return;
  }
  const r = S.resume;
  if (r && S.byKey.has(r.key)) {
    const t = S.byKey.get(r.key);
    const list = visibleList();
    S.queue = list.some(x => x.key === t.key) ? list.map(x => x.key) : [t.key];
    S.qi = S.queue.indexOf(t.key);
    S.resume = null;
    startTrack(t, r.at || 0);
    return;
  }
  const list = visibleList();
  if (list.length) playFrom(list, 0);
}

function saveLast() {
  let key = '', at = 0;
  const audio = $('audio');
  if (S.current && audio.src) {
    key = S.current;
    at = audio.currentTime || 0;
    if (audio.ended) at = 0;
  } else if (S.resume) { key = S.resume.key; at = S.resume.at || 0; }
  S.card.saveLast(key, at, S.speed);
  persistCard();
}

function restoreLast() {
  const last = S.card.last;
  if (!last) return;
  if (!localStorage.getItem(LS.speed) && last.speed) S.speed = clampSpeed(last.speed);
  if (!last.key || !S.byKey.has(last.key)) return;
  const t = S.byKey.get(last.key);
  const at = last.at >= 1 && (!t.duration || last.at < t.duration - 2) ? last.at : 0;
  S.resume = { key: last.key, at };
}

function toggleLike(key) {
  if (S.card.liked.has(key)) S.card.liked.delete(key); else S.card.liked.add(key);
  S.card.saveLiked();
  persistCard();
  updatePlayer();
  if (!S.page && S.tab === 'liked') renderMain();
}

function setSpeed(v) {
  v = clampSpeed(v);
  S.speed = v;
  $('audio').playbackRate = v;
  try { localStorage.setItem(LS.speed, String(v)); } catch (e) {}
  $('pspeed').textContent = speedText(v);
  saveLast();
}

function tick() {
  if (!$('audio').paused) { drawProgress(); requestAnimationFrame(tick); }
}

function drawProgress() {
  const audio = $('audio');
  const t = nowTrack();
  if (!t) return;
  let cur = 0, dur = t.duration || 0;
  if (S.current && audio.src) {
    cur = audio.currentTime || 0;
    if (isFinite(audio.duration) && audio.duration > 0) dur = audio.duration;
  } else if (S.resume) cur = S.resume.at || 0;
  const seek = $('pseek');
  if (!S.dragging) {
    seek.max = String(Math.max(1, dur || 1));
    seek.value = String(Math.min(cur, parseFloat(seek.max)));
    $('ptime').textContent = clock(cur);
  }
  $('pend').textContent = dur ? clock(dur) : '--:--';
  seek.disabled = !(S.current && audio.src) || !dur;
}

function updatePlayer() {
  const bar = $('player');
  const t = nowTrack();
  if (!t) { bar.hidden = true; return; }
  bar.hidden = false;
  const img = $('pcover'), tile = $('ptile');
  if (t.coverUrl) { img.src = t.coverUrl; img.hidden = false; tile.hidden = true; }
  else { img.hidden = true; img.removeAttribute('src'); tile.hidden = false; tile.textContent = initial(t.album || t.title); tile.style.background = tileColor(t.album || t.title); }
  $('ptitle').textContent = t.title;
  $('partist').textContent = t.artist || 'Unknown artist';
  const like = $('plike');
  const liked = S.card.liked.has(S.current || (S.resume && S.resume.key) || '');
  like.innerHTML = liked ? ICONS.heartFill : ICONS.heart;
  like.classList.toggle('on', liked);
  const playing = !!S.current && !audioPaused();
  $('pplay').innerHTML = playing ? ICONS.pause : ICONS.play;
  $('pplay').setAttribute('aria-label', playing ? 'Pause' : 'Play');
  $('pshuffle').classList.toggle('on', S.shuffle);
  $('prepeat').classList.toggle('on', S.repeat);
  $('pspeed').textContent = speedText(S.speed);
  drawProgress();
  mediaSession(t);
}

function mediaSession(t) {
  if (!('mediaSession' in navigator)) return;
  try {
    navigator.mediaSession.metadata = new MediaMetadata({
      title: t.title, artist: t.artist || 'Unknown artist', album: t.album || '',
      artwork: t.coverUrl ? [{ src: t.coverUrl, sizes: '512x512' }] : [],
    });
    navigator.mediaSession.playbackState = S.current && !audioPaused() ? 'playing' : 'paused';
    if (S.current && $('audio').duration && isFinite($('audio').duration)) {
      try { navigator.mediaSession.setPositionState({ duration: $('audio').duration, position: Math.min($('audio').currentTime || 0, $('audio').duration) }); } catch (e) {}
    }
  } catch (e) {}
}

// ---- sheets ----

function openSheet(title, nodes) {
  const card = $('sheetCard');
  card.replaceChildren();
  card.appendChild(el('div', { class: 'sheetHead' },
    el('div', { class: 'sheetTitle', text: title }),
    el('button', { class: 'ico', 'aria-label': 'Close', html: ICONS.close, onclick: closeSheet })));
  for (const n of nodes) if (n) card.appendChild(n);
  $('sheet').hidden = false;
}
function closeSheet() { $('sheet').hidden = true; }

let toastTimer = null;
function toast(text, sticky) {
  const t = $('toast');
  t.textContent = text;
  t.hidden = false;
  if (toastTimer) { clearTimeout(toastTimer); toastTimer = null; }
  if (!sticky) toastTimer = setTimeout(() => { t.hidden = true; }, 2600);
}

function openSongSheet(t) {
  const list = visibleList();
  const items = [];
  items.push(menuBtn('play', 'Play', '', () => {
    closeSheet();
    const at = list.findIndex(x => x.key === t.key);
    if (at >= 0) playFrom(list, at); else playFrom([t], 0);
  }));
  const liked = S.card.liked.has(t.key);
  items.push(menuBtn(liked ? 'heartFill' : 'heart', liked ? 'Unlike' : 'Like', '', () => { toggleLike(t.key); closeSheet(); }));
  items.push(menuBtn('plus', 'Add to playlist...', '', () => openAddSheet(t)));
  if (S.page && S.page.kind === 'playlist') {
    items.push(menuBtn('trash', 'Remove from this playlist', 'danger', () => {
      S.card.removeFromPlaylist(S.page.name, t.key);
      persistCard();
      closeSheet();
      render();
      toast('Removed from the playlist');
    }));
  }
  if (t.album) items.push(menuBtn('', 'Go to ' + short(t.album, 28), '', () => { closeSheet(); openAlbum(t.album); }));
  if (t.artist) items.push(menuBtn('', 'Go to ' + short(t.artist, 28), '', () => { closeSheet(); openArtist(t.artist); }));
  openSheet(t.title, items);
}

function openAddSheet(t) {
  const items = [];
  for (const name of S.card.playlistOrder) {
    if (!S.card.playlists.has(name)) continue;
    items.push(menuBtn('plus', name, '', () => {
      S.card.addToPlaylist(name, t.key);
      persistCard();
      closeSheet();
      toast(`Added to ${name}`);
      if (S.page && S.page.kind === 'playlist') render();
    }));
  }
  items.push(menuBtn('plus', 'New playlist...', '', () => {
    const name = cleanName(prompt('Playlist name', ''));
    if (!name) return;
    if (S.card.playlists.has(name)) { toast('There is already a playlist called ' + name + '.'); return; }
    S.card.createPlaylist(name);
    S.card.addToPlaylist(name, t.key);
    persistCard();
    closeSheet();
    render();
    toast(`Added to ${name}`);
  }));
  openSheet('Add to playlist', items);
}

function openSpeedSheet() {
  const label = el('div', { class: 'speedSheetLabel', text: speedText(S.speed) });
  const range = el('input', {
    type: 'range', class: 'speedRange', min: '0.25', max: '5', step: '0.025', value: String(S.speed),
    oninput: (e) => { setSpeed(parseFloat(e.target.value)); label.textContent = speedText(S.speed); },
  });
  const list = el('div', { class: 'speedList' });
  for (let k = 0; k <= 190; k++) {
    const v = (10 + k) * 0.025;
    list.appendChild(el('button', {
      class: 'speedItem' + (Math.abs(v - S.speed) < 0.0125 ? ' on' : ''), text: speedText(v),
      onclick: () => { setSpeed(v); closeSheet(); },
    }));
  }
  openSheet('Playback speed', [label, range, list]);
  requestAnimationFrame(() => { const on = list.querySelector('.on'); if (on) on.scrollIntoView({ block: 'center' }); });
}

function openDataSheet() {
  const n = S.tracks.length;
  const bytes = S.tracks.reduce((a, t) => a + (t.size || 0), 0);
  const nodes = [];
  nodes.push(el('div', { class: 'cardInfo' },
    el('div', { text: S.root || 'Your music' }),
    el('div', { class: 'small', text: `${n} song${n === 1 ? '' : 's'} \u00b7 ${fmtBytes(bytes)} copied into this app` })));
  if (installPrompt) {
    nodes.push(menuBtn('download', 'Install Cardify on this device', '', () => {
      const prompt = installPrompt;
      installPrompt = null;
      closeSheet();
      try { prompt.prompt(); } catch (e) {}
    }));
  }
  const standalone = (window.matchMedia && window.matchMedia('(display-mode: standalone)').matches) || navigator.standalone === true;
  if (!standalone && !installPrompt) {
    nodes.push(el('p', { class: 'small', text: 'Keep Cardify on your home screen: on Android, Chrome\'s menu has Add to home screen or Install app; on iPhone and iPad, Safari\'s Share menu has Add to Home Screen.' }));
  }
  nodes.push(menuBtn('plus', 'Open more music...', '', () => { closeSheet(); $('folderInput').click(); }));
  nodes.push(menuBtn('download', 'Save cardify.txt', '', () => { closeSheet(); exportCard(); }));
  if (!IS_IOS) {
    nodes.push(el('div', { class: 'row2' }, el('span', { text: 'Volume' }),
      el('input', { type: 'range', min: '0', max: '1', step: '0.01', value: String(S.volume), oninput: (e) => setVolume(parseFloat(e.target.value)) })));
  }
  nodes.push(menuBtn('trash', 'Remove everything from this device', 'danger', () => {
    if (confirm('Remove all songs, playlists and likes that Cardify for web keeps on this device? Your card is not touched.')) { closeSheet(); clearAll(false); }
  }));
  nodes.push(el('p', { class: 'small', text: 'Pick a card folder to add the songs from it. Everything is kept in this app\'s storage on this device and nothing is uploaded. Save cardify.txt writes your likes, playlists and last song in the card\'s own file, to put back on the card.' }));
  nodes.push(el('p', { class: 'small', text: `Cardify for web ${VERSION}. Music videos, Spotify and the visualizers are desktop only.` }));
  openSheet('Your card', nodes);
}

function setVolume(v) {
  S.volume = clamp01(v);
  try { $('audio').volume = S.volume; } catch (e) {}
  try { localStorage.setItem(LS.volume, String(S.volume)); } catch (e) {}
}

function exportCard() {
  const text = S.card.text();
  const blob = new Blob([text], { type: 'text/plain' });
  const file = new File([blob], 'cardify.txt', { type: 'text/plain' });
  const download = () => {
    const url = URL.createObjectURL(blob);
    const a = el('a', { href: url, download: 'cardify.txt' });
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 30000);
    toast('cardify.txt saved');
  };
  if (navigator.canShare && navigator.canShare({ files: [file] })) {
    navigator.share({ files: [file], title: 'cardify.txt' }).catch((e) => { if (!e || e.name !== 'AbortError') download(); });
  } else download();
}

function newPlaylistPrompt() {
  const name = cleanName(prompt('Playlist name', ''));
  if (!name) return;
  if (S.card.playlists.has(name)) { toast('There is already a playlist called ' + name + '.'); return; }
  S.card.createPlaylist(name);
  persistCard();
  openPlaylist(name);
}

function renamePlaylistPrompt(name) {
  const next = cleanName(prompt('Playlist name', name));
  if (!next || next === name) return;
  if (!S.card.renamePlaylist(name, next)) { toast('There is already a playlist called ' + next + '.'); return; }
  persistCard();
  S.page = { kind: 'playlist', name: next };
  render();
}

function deletePlaylistConfirm(name) {
  if (!confirm(`Delete the playlist "${name}"? The songs stay where they are.`)) return;
  S.card.deletePlaylist(name);
  persistCard();
  S.page = null;
  render();
  toast('Playlist deleted');
}

// ---- wiring ----

function initIcons() {
  $('dataBtn').innerHTML = ICONS.gear;
  $('pshuffle').innerHTML = ICONS.shuffle;
  $('pprev').innerHTML = ICONS.prev;
  $('pnext').innerHTML = ICONS.next;
  $('pplay').innerHTML = ICONS.play;
  $('prepeat').innerHTML = ICONS.repeat;
  $('plike').innerHTML = ICONS.heart;
}

function bindAudio() {
  const audio = $('audio');
  audio.addEventListener('play', () => { S.playing = true; updatePlayer(); tick(); });
  audio.addEventListener('pause', () => { S.playing = false; updatePlayer(); });
  audio.addEventListener('ended', () => {
    if (!S.current) return;
    if (S.repeat || S.queue.length <= 1) {
      const t = S.byKey.get(S.current);
      if (t) startTrack(t, 0);
      return;
    }
    step(1);
  });
  audio.addEventListener('timeupdate', drawProgress);
  audio.addEventListener('durationchange', drawProgress);
  audio.addEventListener('loadedmetadata', () => {
    const t = S.current ? S.byKey.get(S.current) : null;
    if (t) rememberDuration(t);
    drawProgress();
  });
  audio.addEventListener('error', () => {
    if (!audio.src) return;
    S.playing = false;
    updatePlayer();
    toast("This song can't play in this browser.");
  });
  if ('mediaSession' in navigator) {
    try {
      navigator.mediaSession.setActionHandler('play', () => togglePlay());
      navigator.mediaSession.setActionHandler('pause', () => { $('audio').pause(); });
      navigator.mediaSession.setActionHandler('previoustrack', () => step(-1));
      navigator.mediaSession.setActionHandler('nexttrack', () => step(1));
      navigator.mediaSession.setActionHandler('seekto', (d) => {
        if (S.current && d && isFinite(d.seekTime)) { try { $('audio').currentTime = d.seekTime; } catch (e) {} }
      });
    } catch (e) {}
  }
}

function bindChrome() {
  for (const b of document.querySelectorAll('#tabs button')) {
    b.addEventListener('click', () => { S.tab = b.dataset.tab; S.page = null; render(); $('main').scrollTop = 0; });
  }
  $('search').addEventListener('input', (e) => { S.search = e.target.value; renderMain(); });
  $('dataBtn').addEventListener('click', openDataSheet);
  $('folderInput').addEventListener('change', (e) => { const fl = e.target.files; e.target.value = ''; importPicked(fl); });
  $('filesInput').addEventListener('change', (e) => { const fl = e.target.files; e.target.value = ''; importPicked(fl); });
  $('pickFolder').addEventListener('click', () => $('folderInput').click());
  $('pickFiles').addEventListener('click', () => $('filesInput').click());
  $('sheet').addEventListener('click', (e) => { if (e.target === $('sheet')) closeSheet(); });
  $('pplay').addEventListener('click', togglePlay);
  $('pnext').addEventListener('click', () => step(1));
  $('pprev').addEventListener('click', () => step(-1));
  $('pshuffle').addEventListener('click', () => { S.shuffle = !S.shuffle; try { localStorage.setItem(LS.shuffle, S.shuffle ? '1' : ''); } catch (e) {} updatePlayer(); });
  $('prepeat').addEventListener('click', () => { S.repeat = !S.repeat; try { localStorage.setItem(LS.repeat, S.repeat ? '1' : ''); } catch (e) {} updatePlayer(); });
  $('pspeed').addEventListener('click', openSpeedSheet);
  $('plike').addEventListener('click', () => { const k = S.current || (S.resume && S.resume.key); if (k) toggleLike(k); });
  $('ptitle').addEventListener('click', () => { const t = nowTrack(); if (t) openAlbum(t.album); });
  $('partist').addEventListener('click', () => { const t = nowTrack(); if (t && t.artist) openArtist(t.artist); });
  const seek = $('pseek');
  seek.addEventListener('input', () => { S.dragging = true; $('ptime').textContent = clock(parseFloat(seek.value)); });
  const applySeek = () => {
    if (!S.dragging) return;
    S.dragging = false;
    const v = parseFloat(seek.value);
    if (S.current && $('audio').src && isFinite(v)) { try { $('audio').currentTime = v; } catch (e) {} }
    drawProgress();
  };
  seek.addEventListener('change', applySeek);
  seek.addEventListener('pointerup', applySeek);
  seek.addEventListener('touchend', applySeek);
  window.addEventListener('pagehide', saveLast);
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') saveLast(); });
  window.addEventListener('keydown', (e) => {
    const tag = (e.target && e.target.tagName) || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;
    if (e.code === 'Space') { e.preventDefault(); togglePlay(); }
    else if (e.code === 'ArrowRight' && e.shiftKey) step(1);
    else if (e.code === 'ArrowLeft' && e.shiftKey) step(-1);
  });
}

function registerWorker() {
  if (!('serviceWorker' in navigator)) return;
  try { navigator.serviceWorker.register('sw.js').catch(() => {}); } catch (e) {}
}

async function boot() {
  initIcons();
  bindChrome();
  bindAudio();
  S.speed = clampSpeed(num(localStorage.getItem(LS.speed), 1));
  S.volume = clamp01(num(localStorage.getItem(LS.volume), 0.8));
  S.shuffle = localStorage.getItem(LS.shuffle) === '1';
  S.repeat = localStorage.getItem(LS.repeat) === '1';
  S.card = new CardStore(localStorage.getItem(LS.card) || '');
  S.root = localStorage.getItem(LS.root) || '';
  try {
    db = await openDb();
    await loadCovers();
    await loadTracks();
  } catch (e) {
    toast('This browser would not let Cardify keep its data.');
  }
  restoreLast();
  try { $('audio').volume = S.volume; $('audio').playbackRate = S.speed; } catch (e) {}
  $('pspeed').textContent = speedText(S.speed);
  render();
  registerWorker();
}

window.addEventListener('DOMContentLoaded', boot);
