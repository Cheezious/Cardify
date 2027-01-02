// The card's cardify.txt: the same sections Cardify on the computer writes. The web version
// reads the playlists, likes, recent songs, labels and the last song out of it, keeps any
// section it does not use exactly as it was, and writes the file back out in the same shape,
// so a cardify.txt saved from here can go straight back onto the card.
'use strict';
const CardStore = (() => {
  const HEAD = "# Cardify keeps this card's playlists, plays, likes and settings here.\n";
  const MARK = '## cardify: ';

  function clampSpeed(s) { return Math.min(5, Math.max(0.25, s)); }
  function lines(text) { return text ? text.split('\n') : []; }
  function clean(text) { return String(text).replace(/[\t\r\n]/g, ' '); }

  function parse(text) {
    const sections = [];
    for (const line of String(text || '').split('\n')) {
      if (line.startsWith(MARK)) sections.push({ name: line.slice(MARK.length).trim(), text: '' });
      else if (sections.length) sections[sections.length - 1].text += line + '\n';
    }
    return sections;
  }

  function build(sections) {
    let out = HEAD;
    for (const s of sections) {
      out += MARK + s.name + '\n' + s.text;
      if (s.text && !s.text.endsWith('\n')) out += '\n';
    }
    return out;
  }

  class Store {
    constructor(text) {
      this.sections = parse(text);
      this.refresh();
    }

    refresh() {
      this.liked = new Set(lines(this.section('liked.txt')).filter(Boolean));
      this.playlists = new Map();
      for (const line of lines(this.section('playlists.txt'))) {
        const i = line.indexOf('\t');
        if (i < 0) continue;
        const name = line.slice(0, i), key = line.slice(i + 1);
        if (!this.playlists.has(name)) this.playlists.set(name, []);
        if (key) this.playlists.get(name).push(key);
      }
      this.playlistOrder = lines(this.section('playlist-order.txt')).filter(n => n && this.playlists.has(n));
      for (const n of this.playlists.keys()) if (!this.playlistOrder.includes(n)) this.playlistOrder.push(n);
      this.recent = lines(this.section('recent.txt')).filter(Boolean);
      this.labels = new Map();
      for (const line of lines(this.section('labels.txt'))) {
        const i = line.indexOf('\t');
        if (i >= 0) this.labels.set(line.slice(i + 1), line.slice(0, i));
      }
      this.last = null;
      const first = lines(this.section('last.txt')).find(l => l.length);
      if (first !== undefined) {
        const p = first.split('\t');
        const at = parseFloat(p[1]);
        const speed = parseFloat(p[2]);
        if (p[0] !== undefined && isFinite(at) && at >= 0) {
          this.last = { key: p[0], at, speed: isFinite(speed) && speed > 0 ? clampSpeed(speed) : 1 };
        }
      }
    }

    section(name) {
      const s = this.sections.find(x => x.name === name);
      return s ? s.text : null;
    }

    set(name, text) {
      const s = this.sections.find(x => x.name === name);
      if (s) s.text = text;
      else this.sections.push({ name, text });
    }

    text() { return build(this.sections); }

    // keys the store knows about, to match songs picked by file name alone to their card path
    knownKeys() {
      const out = new Set();
      for (const k of this.liked) out.add(k);
      for (const keys of this.playlists.values()) for (const k of keys) out.add(k);
      for (const k of this.recent) out.add(k);
      if (this.last && this.last.key) out.add(this.last.key);
      for (const k of this.labels.keys()) if (k.startsWith('song\t')) out.add(k.slice(5));
      return out;
    }

    saveLiked() { this.set('liked.txt', [...this.liked].join('\n')); }

    savePlaylists() {
      let text = '';
      for (const [name, keys] of this.playlists) {
        if (!keys.length) text += name + '\t\n';
        for (const key of keys) text += name + '\t' + key + '\n';
      }
      this.set('playlists.txt', text);
    }

    savePlaylistOrder() { this.set('playlist-order.txt', this.playlistOrder.join('\n')); }

    saveRecent() { this.set('recent.txt', this.recent.join('\n')); }

    saveLast(key, at, speed) {
      this.set('last.txt', (key || '') + '\t' + Math.max(0, at || 0).toFixed(2) + '\t' + clampSpeed(speed || 1).toFixed(3) + '\n');
      this.last = { key: key || '', at: Math.max(0, at || 0), speed: clampSpeed(speed || 1) };
    }

    createPlaylist(name) {
      name = clean(name).trim();
      if (!name || this.playlists.has(name)) return '';
      this.playlists.set(name, []);
      this.playlistOrder.push(name);
      this.savePlaylists();
      this.savePlaylistOrder();
      return name;
    }

    renamePlaylist(old, next) {
      next = clean(next).trim();
      if (!next || next === old || !this.playlists.has(old) || this.playlists.has(next)) return false;
      const keys = this.playlists.get(old);
      const map = new Map();
      for (const [n, k] of this.playlists) map.set(n === old ? next : n, k);
      this.playlists = map;
      this.playlistOrder = this.playlistOrder.map(n => (n === old ? next : n));
      this.savePlaylists();
      this.savePlaylistOrder();
      return true;
    }

    deletePlaylist(name) {
      this.playlists.delete(name);
      this.playlistOrder = this.playlistOrder.filter(n => n !== name);
      this.savePlaylists();
      this.savePlaylistOrder();
    }

    addToPlaylist(name, key) {
      if (!this.playlists.has(name)) return false;
      const keys = this.playlists.get(name);
      if (!keys.includes(key)) keys.push(key);
      this.savePlaylists();
      return true;
    }

    removeFromPlaylist(name, key) {
      const keys = this.playlists.get(name);
      if (!keys) return;
      const at = keys.indexOf(key);
      if (at >= 0) { keys.splice(at, 1); this.savePlaylists(); }
    }

    setRecent(key) {
      this.recent = [key, ...this.recent.filter(k => k !== key)].slice(0, 50);
      this.saveRecent();
    }
  }

  return Store;
})();
