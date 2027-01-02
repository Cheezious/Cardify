// Reads the title, artist, album, track number and cover picture out of a song file from the
// bytes the browser can slice out of a File: ID3v2 and ID3v1 (MP3), MP4/M4A, FLAC and Ogg
// Vorbis/Opus comments. Whatever it cannot find stays empty, and the file is still playable.
'use strict';
const TAGS = (() => {
  const utf8 = new TextDecoder('utf-8');
  const latin1 = new TextDecoder('latin1');
  const utf16le = new TextDecoder('utf-16le');
  const utf16be = new TextDecoder('utf-16be');

  function clean(s) { return s ? s.replace(/\0/g, '').trim() : ''; }
  function decode(bytes, enc) {
    if (!bytes.length) return '';
    if (enc === 1) {
      if (bytes.length >= 2 && bytes[0] === 0xff && bytes[1] === 0xfe) return clean(utf16le.decode(bytes.subarray(2)));
      if (bytes.length >= 2 && bytes[0] === 0xfe && bytes[1] === 0xff) return clean(utf16be.decode(bytes.subarray(2)));
      return clean(utf16le.decode(bytes));
    }
    if (enc === 2) return clean(utf16be.decode(bytes));
    if (enc === 3) return clean(utf8.decode(bytes));
    return clean(latin1.decode(bytes));
  }
  function fourcc(b, at) { return String.fromCharCode(b[at], b[at + 1], b[at + 2], b[at + 3]); }
  function u32be(b, at) { return ((b[at] << 24) | (b[at + 1] << 16) | (b[at + 2] << 8) | b[at + 3]) >>> 0; }
  function synchsafe(b, at) { return ((b[at] & 0x7f) << 21) | ((b[at + 1] & 0x7f) << 14) | ((b[at + 2] & 0x7f) << 7) | (b[at + 3] & 0x7f); }
  function mag(blob, at, n = 4) {
    if (!blob) return '';
    let s = '';
    for (let i = 0; i < n; i++) s += String.fromCharCode(blob[at + i] || 0);
    return s;
  }

  // ---- ID3v2 / ID3v1 ----

  function id3v2(b) {
    const o = {};
    if (b.length < 10 || mag(b, 0, 3) !== 'ID3') return o;
    const ver = b[3], flags = b[5];
    const size = synchsafe(b, 6);
    let at = 10;
    if (flags & 0x40 && ver >= 3) {
      if (ver === 4) at += synchsafe(b, at);
      else at += u32be(b, at) + 4;
    }
    const end = Math.min(b.length, 10 + size);
    const idlen = ver === 2 ? 3 : 4, hlen = ver === 2 ? 6 : 10;
    while (at + hlen <= end) {
      if (b[at] === 0) break;
      const id = String.fromCharCode(...b.subarray(at, at + idlen));
      if (!/^[A-Z0-9]+$/.test(id)) break;
      let fsize;
      if (ver === 2) fsize = (b[at + 3] << 16) | (b[at + 4] << 8) | b[at + 5];
      else if (ver === 4) fsize = synchsafe(b, at + 4);
      else fsize = u32be(b, at + 4);
      const body = b.subarray(at + hlen, Math.min(end, at + hlen + fsize));
      at += hlen + fsize;
      if (!body.length) continue;
      const e = body[0];
      if (id === 'TIT2' || id === 'TT2') o.title = decode(body.subarray(1), e) || o.title;
      else if (id === 'TPE1' || id === 'TP1') o.artist = decode(body.subarray(1), e) || o.artist;
      else if (id === 'TALB' || id === 'TAL') o.album = decode(body.subarray(1), e) || o.album;
      else if (id === 'TPE2' || id === 'TP2') o.albumArtist = decode(body.subarray(1), e) || o.albumArtist;
      else if (id === 'TRCK' || id === 'TRK') o.track = parseInt(decode(body.subarray(1), e), 10) || o.track || 0;
      else if (id === 'APIC' || id === 'PIC') {
        let p = 1, mime = '';
        if (id === 'PIC') { mime = 'image/' + latin1.decode(body.subarray(p, p + 3)).toLowerCase(); p += 3; }
        else { const m = p; while (p < body.length && body[p] !== 0) p++; mime = latin1.decode(body.subarray(m, p)).toLowerCase(); p++; }
        const kind = body[p++];
        if (e === 1 || e === 2) { while (p + 1 < body.length && !(body[p] === 0 && body[p + 1] === 0)) p += 2; p += 2; }
        else { while (p < body.length && body[p] !== 0) p++; p++; }
        const data = body.subarray(p);
        if (data.length && (!o.cover || (kind === 3 && !o.front))) {
          o.cover = { bytes: data.slice(), mime: mime || 'image/jpeg' };
          if (kind === 3) o.front = true;
        }
      }
    }
    delete o.front;
    return o;
  }

  function id3v1(tail) {
    const o = {};
    if (tail.length < 128 || mag(tail, tail.length - 128, 3) !== 'TAG') return o;
    const b = tail.subarray(tail.length - 128);
    o.title = clean(latin1.decode(b.subarray(3, 33)));
    o.artist = clean(latin1.decode(b.subarray(33, 63)));
    o.album = clean(latin1.decode(b.subarray(63, 93)));
    if (b[125] === 0 && b[126] !== 0) o.track = b[126];
    return o;
  }

  // ---- MP4 / M4A ----

  function eachAtom(b, s, e, fn) {
    let at = s;
    while (at + 8 <= e) {
      let size = u32be(b, at);
      const type = fourcc(b, at + 4);
      let head = 8;
      if (size === 1) {
        if (at + 16 > e) break;
        size = u32be(b, at + 12) * 4294967296 + u32be(b, at + 8);
        head = 16;
      } else if (size === 0) size = e - at;
      if (size < head || at + size > e) break;
      fn(type, at + head, at + size);
      at += size;
    }
  }

  function walk(b, s, e, path, o) {
    eachAtom(b, s, e, (t, a, z) => {
      if (t !== path[0]) return;
      if (path.length === 1) parseIlst(b, a, z, o);
      else walk(b, t === 'meta' ? a + 4 : a, z, path.slice(1), o);
    });
  }

  function parseIlst(b, s, e, o) {
    eachAtom(b, s, e, (name, a, z) => {
      eachAtom(b, a, z, (dt, da, dz) => {
        if (dt !== 'data') return;
        const kind = u32be(b, da);
        const payload = b.subarray(da + 8, dz);
        if (name === '\u00a9nam') o.title = o.title || clean(utf8.decode(payload));
        else if (name === '\u00a9ART') o.artist = o.artist || clean(utf8.decode(payload));
        else if (name === '\u00a9alb') o.album = o.album || clean(utf8.decode(payload));
        else if (name === 'aART') o.albumArtist = o.albumArtist || clean(utf8.decode(payload));
        else if (name === 'trkn' && payload.length >= 4) o.track = o.track || ((payload[2] << 8) | payload[3]);
        else if (name === 'covr' && !o.cover && payload.length) o.cover = { bytes: payload.slice(), mime: kind === 14 ? 'image/png' : 'image/jpeg' };
      });
    });
  }

  function mp4Buffer(b, o) {
    if (b.length < 8) return false;
    let at = 0;
    while (at + 8 <= b.length) {
      let size = u32be(b, at);
      const type = fourcc(b, at + 4);
      let head = 8;
      if (size === 1) {
        if (at + 16 > b.length) return false;
        size = u32be(b, at + 12) * 4294967296 + u32be(b, at + 8);
        head = 16;
      } else if (size === 0) size = b.length - at;
      if (size < head) return false;
      if (type === 'moov') {
        if (at + size > b.length) return false;
        walk(b, at + head, at + size, ['udta', 'meta', 'ilst'], o);
        return true;
      }
      at += size;
    }
    return false;
  }

  async function mp4(file) {
    const o = {};
    const first = new Uint8Array(await file.slice(0, Math.min(file.size, 2 * 1024 * 1024)).arrayBuffer());
    if (mp4Buffer(first, o)) return o;
    if (file.size > first.length) {
      const start = Math.max(0, file.size - 6 * 1024 * 1024);
      const tail = new Uint8Array(await file.slice(start, file.size).arrayBuffer());
      mp4Buffer(tail, o);
    }
    return o;
  }

  // ---- FLAC / Ogg ----

  function base64Bytes(s) {
    try {
      const bin = atob(s.replace(/\s+/g, ''));
      const out = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
      return out;
    } catch (e) { return null; }
  }

  function vorbisComment(b, s, e, o) {
    let at = s;
    const u32 = () => { const v = (b[at] | (b[at + 1] << 8) | (b[at + 2] << 16) | (b[at + 3] << 24)) >>> 0; at += 4; return v; };
    if (at + 4 > e) return;
    const vendor = u32();
    at += vendor;
    if (at + 4 > e) return;
    const count = u32();
    for (let i = 0; i < count && at + 4 <= e; i++) {
      const len = u32();
      if (at + len > e) break;
      const str = utf8.decode(b.subarray(at, at + len));
      at += len;
      const eq = str.indexOf('=');
      if (eq < 0) continue;
      const k = str.slice(0, eq).toUpperCase(), v = clean(str.slice(eq + 1));
      if (k === 'TITLE') o.title = o.title || v;
      else if (k === 'ARTIST') o.artist = o.artist || v;
      else if (k === 'ALBUM') o.album = o.album || v;
      else if (k === 'ALBUMARTIST') o.albumArtist = o.albumArtist || v;
      else if (k === 'TRACKNUMBER') o.track = o.track || parseInt(v, 10) || 0;
      else if (k === 'METADATA_BLOCK_PICTURE' && !o.cover) {
        const pic = base64Bytes(v);
        if (pic) picture(pic, 0, pic.length, o);
      }
    }
  }

  function picture(b, s, e, o) {
    let at = s;
    const u32 = () => { const v = u32be(b, at); at += 4; return v; };
    if (at + 4 > e) return;
    const kind = u32();
    if (at + 4 > e) return;
    const ml = u32();
    const mime = latin1.decode(b.subarray(at, at + ml));
    at += ml;
    if (at + 4 > e) return;
    const dl = u32();
    at += dl + 16;
    if (at + 4 > e) return;
    const len = u32();
    const data = b.subarray(at, Math.min(e, at + len));
    if (data.length && (!o.cover || (kind === 3 && !o.front))) {
      o.cover = { bytes: data.slice(), mime: (mime || 'image/jpeg').toLowerCase() };
      if (kind === 3) o.front = true;
    }
    delete o.front;
  }

  function flac(b) {
    const o = {};
    let at = 4;
    while (at + 4 <= b.length) {
      const last = b[at] & 0x80, type = b[at] & 0x7f;
      const len = (b[at + 1] << 16) | (b[at + 2] << 8) | b[at + 3];
      const s = at + 4, e = Math.min(b.length, s + len);
      if (type === 4) vorbisComment(b, s, e, o);
      else if (type === 6) picture(b, s, e, o);
      at = s + len;
      if (last) break;
    }
    return o;
  }

  function chunks(list) {
    let n = 0;
    for (const c of list) n += c.length;
    const out = new Uint8Array(n);
    let at = 0;
    for (const c of list) { out.set(c, at); at += c.length; }
    return out;
  }

  function ogg(b) {
    const o = {};
    let at = 0, cur = [], packets = 0;
    while (at + 27 <= b.length && packets < 3) {
      if (fourcc(b, at) !== 'OggS') break;
      const segs = b[at + 26];
      if (at + 27 + segs > b.length) break;
      let data = at + 27 + segs;
      for (let i = 0; i < segs; i++) {
        const len = b[at + 27 + i];
        if (data + len > b.length) return o;
        cur.push(b.subarray(data, data + len));
        data += len;
        if (len < 255) {
          const packet = chunks(cur);
          cur = [];
          packets++;
          if (packets === 2) {
            if (packet[0] === 3 && mag(packet, 1, 6) === 'vorbis') vorbisComment(packet, 7, packet.length, o);
            else if (mag(packet, 0) === 'Opus') vorbisComment(packet, 8, packet.length, o);
          }
        }
      }
      at = data;
    }
    return o;
  }

  // ---- the front door ----

  async function read(file) {
    const out = { title: '', artist: '', album: '', albumArtist: '', track: 0, cover: null };
    try {
      const head = new Uint8Array(await file.slice(0, Math.min(file.size, 16)).arrayBuffer());
      if (head.length >= 10 && mag(head, 0, 3) === 'ID3') {
        const total = Math.min(file.size, 10 + synchsafe(head, 6));
        const bytes = new Uint8Array(await file.slice(0, total).arrayBuffer());
        Object.assign(out, id3v2(bytes));
        if (file.size > 128 + total) {
          const tail = new Uint8Array(await file.slice(file.size - 128, file.size).arrayBuffer());
          const v1 = id3v1(tail);
          for (const k of ['title', 'artist', 'album', 'track']) if (!out[k] && v1[k]) out[k] = v1[k];
        }
      } else if (head.length >= 12 && mag(head, 4) === 'ftyp') {
        Object.assign(out, await mp4(file));
      } else if (mag(head, 0) === 'fLaC') {
        const bytes = new Uint8Array(await file.slice(0, Math.min(file.size, 8 * 1024 * 1024)).arrayBuffer());
        Object.assign(out, flac(bytes));
      } else if (mag(head, 0) === 'OggS') {
        const bytes = new Uint8Array(await file.slice(0, Math.min(file.size, 2 * 1024 * 1024)).arrayBuffer());
        Object.assign(out, ogg(bytes));
      } else if (file.size > 128) {
        const tail = new Uint8Array(await file.slice(file.size - 128, file.size).arrayBuffer());
        Object.assign(out, id3v1(tail));
      }
    } catch (e) { /* unreadable tags: the song still shows by its file name */ }
    if (out.cover && out.cover.bytes && out.cover.bytes.length) {
      const b = out.cover.bytes;
      let mime = out.cover.mime || 'image/jpeg';
      if (b[0] === 0x89 && b[1] === 0x50) mime = 'image/png';
      else if (b[0] === 0xff && b[1] === 0xd8) mime = 'image/jpeg';
      else if (mag(b, 0) === 'RIFF' && mag(b, 8) === 'WEBP') mime = 'image/webp';
      else if (mag(b, 0) === 'GIF8') mime = 'image/gif';
      out.cover = new Blob([b], { type: mime });
    } else out.cover = null;
    return out;
  }

  return { read };
})();
