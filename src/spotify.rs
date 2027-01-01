// Links a playlist to Spotify: reads its name, cover and tracks, and signs in with a
// client ID of your own when a playlist is private or longer than the public page shows.
// Nothing here touches the screen; the app calls it on its own thread.
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::time::Duration;

// the port of the local listener; register "http://127.0.0.1:8880/callback" for your app
const PORT: u16 = 8880;

// a track on a Spotify playlist. `artists` is the `subtitle` the public page shows
#[derive(Clone, Default)]
pub struct Track { pub title: String, pub artists: String, pub uri: String }

impl Track {
    pub fn link(&self) -> String {
        let id = self.uri.rsplit(':').next().unwrap_or_default();
        if id.is_empty() { String::new() } else { format!("https://open.spotify.com/track/{id}") }
    }
}

pub struct Playlist { pub name: String, pub cover: String, pub tracks: Vec<Track>, pub total: usize }

// "https://open.spotify.com/playlist/37i9dQZF1DX...?si=abc", "spotify:playlist:37i9dQ..." and a
// bare id all name the same playlist
pub fn playlist_id(link: &str) -> Option<String> {
    let link = link.trim();
    if let Some(rest) = link.strip_prefix("spotify:playlist:") { return Some(id_part(rest)); }
    let without = link.split(['?', '#']).next().unwrap_or(link);
    let after = without.split("/playlist/").nth(1).unwrap_or_else(|| {
        // a bare id, or a link of some other shape ending in one
        if !without.contains('/') && !without.contains(':') { without } else { "" }
    });
    let id = id_part(after);
    (!id.is_empty()).then_some(id)
}

fn id_part(text: &str) -> String {
    text.chars().take_while(|c| c.is_ascii_alphanumeric()).collect()
}

// the playlist's id, and the whole link to hand around and open
pub fn link_of(id: &str) -> String { format!("https://open.spotify.com/playlist/{id}") }

fn get(url: &str) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build();
    let body = agent.get(url).set("User-Agent", "Mozilla/5.0 (Macintosh) CardPlayer").call()
        .map_err(|e| format!("Couldn't reach Spotify: {e}"))?
        .into_string().map_err(|e| format!("Couldn't read Spotify's page: {e}"))?;
    Ok(body)
}

// the public embed page carries the playlist as JSON in a __NEXT_DATA__ script tag.
// It shows at most 50 tracks; a full list needs the sign-in
pub fn public_playlist(id: &str) -> Result<Playlist, String> {
    let page = get(&format!("https://open.spotify.com/embed/playlist/{id}"))?;
    parse_page(&page)
}

fn parse_page(page: &str) -> Result<Playlist, String> {
    let start = page.find("__NEXT_DATA__").ok_or("Spotify's page didn't have a playlist in it.")?;
    let json = &page[page[start..].find('>').map(|i| start + i + 1).ok_or("Spotify's page was cut short.")?..];
    let end = json.find("</script>").ok_or("Spotify's page was cut short.")?;
    let json = &json[..end];

    let entity = value_at(json, &["props", "pageProps", "state", "data", "entity"])
        .ok_or("This playlist isn't public, so its page has nothing in it. Sign in to import it.")?;
    let name = string_at(entity, &["name"]).unwrap_or_default();
    let cover = widest(value_at(entity, &["coverArt", "sources"]).unwrap_or("[]"));
    let track_list = value_at(entity, &["trackList"]).ok_or("That page had no track list.")?;
    let tracks: Vec<Track> = array_items(track_list).map(|item| Track {
        title: string_at(item, &["title"]).unwrap_or_default(),
        artists: string_at(item, &["subtitle"]).unwrap_or_default(),
        uri: string_at(item, &["uri"]).unwrap_or_default(),
    }).filter(|t| !t.title.is_empty() || !t.uri.is_empty()).collect();
    let total = value_at(entity, &["trackList"]).and_then(|_| number_at(entity, &["trackCount"])).unwrap_or(tracks.len());
    Ok(Playlist { name, cover, total: total.max(tracks.len()), tracks })
}

// a small reader for the JSON these pages carry: enough to step into objects and arrays by
// key name without dragging in a whole JSON library
fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() && matches!(bytes[at], b' ' | b'\t' | b'\n' | b'\r') { at += 1; }
    at
}

// the end of one value (object, array, string, number, true/false/null) starting at `at`
fn value_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut at = skip_space(bytes, at);
    if at >= bytes.len() { return None; }
    match bytes[at] {
        b'"' => string_end(bytes, at),
        b'{' | b'[' => {
            let (open, close) = (bytes[at], if bytes[at] == b'{' { b'}' } else { b']' });
            let mut depth = 0;
            while at < bytes.len() {
                match bytes[at] {
                    b'"' => { at = string_end(bytes, at)?; continue; }
                    c if c == open => depth += 1,
                    c if c == close => { depth -= 1; if depth == 0 { return Some(at + 1); } }
                    _ => {}
                }
                at += 1;
            }
            None
        }
        _ => {
            // a number or a bare word
            let start = at;
            while at < bytes.len() && !matches!(bytes[at], b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t') { at += 1; }
            (at > start).then_some(at)
        }
    }
}

// the index just past a string's closing quote
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut at = at + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return Some(at + 1),
            _ => at += 1,
        }
    }
    None
}

// the text of a string starting at `at`, with its escapes decoded
fn string_value(text: &str, at: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let end = string_end(bytes, at)?;
    let inner = &text[at + 1..end - 1];
    Some((unescape(inner), end))
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' { out.push(c); continue; }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&hex, 16).ok() {
                    // one half of a pair such as \ud83d\ude00; the halves are read one at a time,
                    // so a half that is a surrogate becomes a placeholder rather than a wrong letter
                    Some(code) if (0xd800..=0xdfff).contains(&code) => out.push('\u{fffd}'),
                    Some(code) => out.push(char::from_u32(code).unwrap_or('\u{fffd}')),
                    None => out.push('\u{fffd}'),
                }
            }
            Some(other) => out.push(other),
            None => break,
        }
    }
    out
}

// the object or array that `keys` leads to from `json`
pub fn value_at<'a>(json: &'a str, keys: &[&str]) -> Option<&'a str> {
    let mut text = json;
    for key in keys {
        text = member(text, key)?;
    }
    Some(text)
}

// the value of `key` in the object `object` starts with
fn member<'a>(object: &'a str, key: &str) -> Option<&'a str> {
    let bytes = object.as_bytes();
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'{') { return None; }
    at += 1;
    loop {
        at = skip_space(bytes, at);
        match bytes.get(at) {
            Some(b'}') | None => return None,
            Some(b',') => { at += 1; continue; }
            Some(b'"') => {}
            _ => return None,
        }
        let (name, next) = string_value(object, at)?;
        at = skip_space(bytes, next);
        if bytes.get(at) != Some(&b':') { return None; }
        at = skip_space(bytes, at + 1);
        let end = value_end(bytes, at)?;
        if name == key { return Some(&object[at..end]); }
        at = end;
    }
}

// Spotify lists a picture's sizes widest first, so the first entry is the biggest
fn widest(sources: &str) -> String {
    array_items(sources).find_map(|s| string_at(s, &["url"])).unwrap_or_default()
}

fn string_at(json: &str, keys: &[&str]) -> Option<String> {
    let value = value_at(json, keys)?;
    if !value.starts_with('"') { return None; }
    string_value(value, 0).map(|(text, _)| text)
}


fn number_at(json: &str, keys: &[&str]) -> Option<usize> {
    value_at(json, keys)?.trim().parse().ok()
}

// each item of an array, as the text of that item
fn array_items(array: &str) -> impl Iterator<Item = &str> {
    let bytes = array.as_bytes();
    let mut at = skip_space(bytes, 0);
    let mut started = false;
    std::iter::from_fn(move || loop {
        if !started {
            if bytes.get(at) != Some(&b'[') { return None; }
            started = true;
            at += 1;
        }
        at = skip_space(bytes, at);
        match bytes.get(at) {
            Some(b']') | None => return None,
            // the comma between two items, not the end of the list
            Some(b',') => at += 1,
            _ => {
                let end = value_end(bytes, at)?;
                let item = &array[at..end];
                at = end;
                return Some(item);
            }
        }
    })
}

// downloads an image to `path`, keeping Spotify's own picture as it is
pub fn download_cover(url: &str, path: &Path) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build();
    let response = agent.get(url).call().map_err(|e| format!("Couldn't download the cover: {e}"))?;
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(path).map_err(|e| format!("Couldn't save the cover: {e}"))?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("Couldn't save the cover: {e}"))?;
    Ok(())
}

// ---- signing in ----
// Authorization Code with PKCE: no client secret, which is what a desktop app can keep.
// The browser comes back to a listener on this Mac, so nothing has to be pasted in.

pub struct Login { pub verifier: String, pub state: String }

pub fn start_login() -> Login {
    Login { verifier: random_text(64), state: random_text(16) }
}

// the address to open in the browser
pub fn authorize_url(client_id: &str, login: &Login) -> String {
    let challenge = base64_url(&sha256(login.verifier.as_bytes()));
    let scopes = "playlist-read-private playlist-read-collaborative";
    format!(
        "https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri={}&state={}&scope={}&code_challenge_method=S256&code_challenge={}",
        encode(client_id), encode(&redirect_uri()), login.state, encode(scopes), challenge
    )
}

fn redirect_uri() -> String { format!("http://127.0.0.1:{PORT}/callback") }

fn encode(text: &str) -> String {
    text.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

// waits for the browser to come back with the code, then trades it for a refresh token.
// The wait gives up after five minutes, so closing the browser tab leaves Sign in usable again
pub fn wait_for_code(login: &Login) -> Result<String, String> {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).map_err(|e| format!("Couldn't listen on port {PORT}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let deadline = std::time::Instant::now() + Duration::from_secs(300);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if std::time::Instant::now() >= deadline { return Err("The browser never came back. Press Sign in to try again.".into()); }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("The browser never came back: {e}")),
        }
    };
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut request = String::new();
    reader.read_line(&mut request).map_err(|e| e.to_string())?;
    let query = request.split_whitespace().nth(1).unwrap_or_default();
    let answer = "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
        <html><body style=\"font-family:sans-serif;padding:2em\"><h2>Cardify is signed in.</h2>\
        <p>You can close this tab and go back to the player.</p></body></html>";
    let _ = stream.write_all(answer.as_bytes());
    let _ = stream.flush();

    let mut found = std::collections::HashMap::new();
    for pair in query.split('?').nth(1).unwrap_or_default().split('&') {
        if let Some((key, value)) = pair.split_once('=') { found.insert(key.to_string(), decode(value)); }
    }
    if let Some(error) = found.get("error") { return Err(format!("Spotify said: {error}")); }
    if found.get("state") != Some(&login.state) { return Err("The sign-in answer didn't match this app's request.".into()); }
    found.remove("code").ok_or_else(|| "Spotify sent no code back.".to_string())
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' && at + 2 < bytes.len() {
            // look at the two bytes after the %, not the text, so a letter like é can't be cut in half
            let pair = &bytes[at + 1..at + 3];
            if pair.iter().all(u8::is_ascii_hexdigit) {
                let hex = [pair[0] as char, pair[1] as char].iter().collect::<String>();
                if let Ok(value) = u8::from_str_radix(&hex, 16) { out.push(value); at += 3; continue; }
            }
        }
        out.push(if bytes[at] == b'+' { b' ' } else { bytes[at] });
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

// the code traded for tokens; the refresh token is what keeps the sign-in after a restart
pub fn exchange_code(client_id: &str, login: &Login, code: &str) -> Result<(String, String), String> {
    let body = format!("grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        encode(code), encode(&redirect_uri()), encode(client_id), login.verifier);
    token_request(&body)
}

pub fn refresh(client_id: &str, refresh_token: &str) -> Result<(String, String), String> {
    let body = format!("grant_type=refresh_token&refresh_token={}&client_id={}", encode(refresh_token), encode(client_id));
    token_request(&body)
}

fn token_request(body: &str) -> Result<(String, String), String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build();
    let response = agent.post("https://accounts.spotify.com/api/token")
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(body);
    let text = match response {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(_, r)) => return Err(format!("Spotify turned the sign-in down: {}", r.into_string().unwrap_or_default())),
        Err(e) => return Err(format!("Couldn't reach Spotify: {e}")),
    };
    let access = string_at(&text, &["access_token"]).ok_or("Spotify sent no access token.")?;
    let refresh = string_at(&text, &["refresh_token"]).unwrap_or_default();
    Ok((access, refresh))
}

// the whole playlist, for a signed-in user: `next` pages are followed to the end
pub fn full_playlist(id: &str, access: &str) -> Result<Playlist, String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build();
    let mut tracks: Vec<Track> = Vec::new();
    let mut url = format!("https://api.spotify.com/v1/playlists/{id}/tracks?limit=100&fields=next,items(track(name,artists(name),uri))");
    let mut name = String::new();
    let mut cover = String::new();
    let mut total = 0;
    let mut pages = 0;
    loop {
        pages += 1;
        if pages > 40 { break; }
        let text = match agent.get(&url).set("Authorization", &format!("Bearer {access}")).call() {
            Ok(r) => r.into_string().map_err(|e| e.to_string())?,
            Err(ureq::Error::Status(_, r)) => return Err(format!("Spotify turned the request down: {}", r.into_string().unwrap_or_default())),
            Err(e) => return Err(format!("Couldn't reach Spotify: {e}")),
        };
        for item in array_items(value_at(&text, &["items"]).unwrap_or("[]")) {
            let track = value_at(item, &["track"]).unwrap_or("{}");
            let title = string_at(track, &["name"]).unwrap_or_default();
            let uri = string_at(track, &["uri"]).unwrap_or_default();
            let artists: Vec<String> = array_items(value_at(track, &["artists"]).unwrap_or("[]"))
                .filter_map(|a| string_at(a, &["name"])).collect();
            tracks.push(Track { title, artists: artists.join(", "), uri });
        }
        match string_at(&text, &["next"]) {
            Some(next) if !next.is_empty() => url = next,
            _ => break,
        }
    }
    // the playlist's own name and cover come from its details endpoint
    if let Ok(r) = agent.get(&format!("https://api.spotify.com/v1/playlists/{id}?fields=name,tracks.total,images(url)")).set("Authorization", &format!("Bearer {access}")).call() {
        if let Ok(text) = r.into_string() {
            name = string_at(&text, &["name"]).unwrap_or_default();
            cover = widest(value_at(&text, &["images"]).unwrap_or("[]"));
            total = number_at(&text, &["tracks", "total"]).unwrap_or(0);
        }
    }
    Ok(Playlist { name, cover, total: total.max(tracks.len()), tracks })
}

// ---- small pieces of cryptography the sign-in needs ----

fn random_text(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    // the system's own random source; there is no rand crate in this project
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = file.read_exact(&mut bytes);
    }
    base64_url(&bytes).chars().take(len).collect()
}

fn base64_url(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 { out.push(TABLE[(n >> 6) as usize & 63] as char); }
        if chunk.len() > 2 { out.push(TABLE[n as usize & 63] as char); }
    }
    out
}

// SHA-256, for the PKCE code challenge
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = data.to_vec();
    let bits = (data.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 { message.push(0); }
    message.extend_from_slice(&bits.to_be_bytes());

    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v[7] = v[6]; v[6] = v[5]; v[5] = v[4];
            v[4] = v[3].wrapping_add(t1);
            v[3] = v[2]; v[2] = v[1]; v[1] = v[0];
            v[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() { out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes()); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_known_answers() {
        let hex = |d: &[u8]| sha256(d).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    #[test]
    fn base64_url_has_no_padding() {
        assert_eq!(base64_url(b"a"), "YQ");
        assert_eq!(base64_url(b"ab"), "YWI");
        assert_eq!(base64_url(b"abc"), "YWJj");
        // the characters + and / of normal base64 become - and _
        assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn a_link_names_its_playlist() {
        let id = "37i9dQZF1DXcBWIGoYBM5M";
        assert_eq!(playlist_id("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc123"), Some(id.into()));
        assert_eq!(playlist_id("spotify:playlist:37i9dQZF1DXcBWIGoYBM5M"), Some(id.into()));
        assert_eq!(playlist_id("  37i9dQZF1DXcBWIGoYBM5M  "), Some(id.into()));
        assert_eq!(playlist_id("open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M"), Some(id.into()));
        assert_eq!(playlist_id("https://example.com/nothing"), None);
        assert_eq!(playlist_id(""), None);
    }

    #[test]
    fn escapes_are_decoded() {
        assert_eq!(unescape("Today\\u2019s Top Hits"), "Today’s Top Hits");
        assert_eq!(unescape("a \\\"quote\\\" and a \\\\ slash"), "a \"quote\" and a \\ slash");
        assert_eq!(unescape("plain"), "plain");
    }

    // the shape of the page Spotify served, cut down to what is read
    const PAGE: &str = r#"<html><body><script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"state":{"data":{"entity":{"type":"playlist","name":"Today\u2019s Top Hits","uri":"spotify:playlist:37i9dQZF1DXcBWIGoYBM5M","coverArt":{"sources":[{"height":640,"url":"https://i.scdn.co/image/ab67706f0000000221a4937872f1dc81e2f37cd1"},{"height":300,"url":"https://i.scdn.co/image/small"}]},"trackList":[{"title":"VOGUE (feat. Tame Impala & FKA Twigs)","subtitle":"Don Toliver, Tame Impala, FKA twigs","uri":"spotify:track:0KZi2EIPlUGzm75Mcp9MGo","entityType":"track"},{"title":"BbY WOW","subtitle":"KAROL G, Judeline, rusowsky","uri":"spotify:track:2sJkq","entityType":"track"}]}}}}}</script></body></html>"#;

    #[test]
    fn the_public_page_is_read() {
        let list = parse_page(PAGE).expect("the page should parse");
        assert_eq!(list.name, "Today’s Top Hits");
        // the widest picture wins, as Spotify lists them largest first
        assert_eq!(list.cover, "https://i.scdn.co/image/ab67706f0000000221a4937872f1dc81e2f37cd1");
        assert_eq!(list.tracks.len(), 2);
        assert_eq!(list.tracks[0].title, "VOGUE (feat. Tame Impala & FKA Twigs)");
        assert_eq!(list.tracks[0].artists, "Don Toliver, Tame Impala, FKA twigs");
        assert_eq!(list.tracks[0].link(), "https://open.spotify.com/track/0KZi2EIPlUGzm75Mcp9MGo");
    }

    #[test]
    fn a_page_without_a_playlist_says_so() {
        assert!(parse_page("<html><body>Page not found</body></html>").is_err());
        assert!(parse_page("<script id=\"__NEXT_DATA__\">{}</script>").is_err());
    }

    #[test]
    fn braces_inside_escaped_strings_do_not_confuse_the_reader() {
        let json = r#"{"a":{"b":"a }\u0022} brace"},"c":[1,2,{"d":"}"}]}"#;
        assert_eq!(string_at(json, &["a", "b"]).as_deref(), Some("a }\u{22}} brace"));
        assert_eq!(array_items(value_at(json, &["c"]).unwrap()).count(), 3);
    }
}
