// Shared by the popup and the background script.
// Talks to the yt-dlp GUI app on this computer only (127.0.0.1).

const APP_URL = "http://127.0.0.1:47813"; // same port as src-tauri/src/bridge.rs

// Sites whose videos often need a logged-in browser. Only these sites'
// cookies are ever read, and only when a link of that same site is sent.
const SITES = [
  { key: "facebook", name: "Facebook", hosts: ["facebook.com", "fb.watch", "fb.com"], cookies: ["facebook.com"] },
  { key: "instagram", name: "Instagram", hosts: ["instagram.com", "instagr.am"], cookies: ["instagram.com"] },
  { key: "tiktok", name: "TikTok", hosts: ["tiktok.com"], cookies: ["tiktok.com"] },
  { key: "x", name: "X", hosts: ["x.com", "twitter.com", "t.co"], cookies: ["x.com", "twitter.com"] },
];

function isWebLink(url) {
  return /^https?:\/\//i.test(url || "");
}

function siteOf(url) {
  let host;
  try {
    host = new URL(url).hostname.toLowerCase();
  } catch {
    return null;
  }
  return SITES.find((s) => s.hosts.some((d) => host === d || host.endsWith("." + d))) || null;
}

function cookieOrigins(site) {
  return site.cookies.map((d) => `https://*.${d}/*`);
}

async function collectCookies(site) {
  const seen = new Set();
  const out = [];
  for (const domain of site.cookies) {
    for (const c of await chrome.cookies.getAll({ domain })) {
      const id = `${c.domain}|${c.path}|${c.name}`;
      if (seen.has(id)) continue;
      seen.add(id);
      out.push({
        domain: c.domain,
        name: c.name,
        value: c.value,
        path: c.path,
        secure: c.secure,
        hostOnly: c.hostOnly,
        expirationDate: c.expirationDate,
      });
    }
  }
  return out;
}

async function getToken() {
  const { token } = await chrome.storage.local.get("token");
  return token || "";
}

/** Throws an Error whose message is one of: not-paired, app-offline, wrong-token, disabled, http-N. */
async function callApp(path, token, body) {
  let res;
  try {
    res = await fetch(APP_URL + path, {
      method: body === undefined ? "GET" : "POST",
      // text/plain keeps this a "simple" request: no CORS preflight.
      headers: { Authorization: `Bearer ${token}`, "Content-Type": "text/plain" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new Error("app-offline");
  }
  if (res.status === 401) throw new Error("wrong-token");
  if (res.status === 403) throw new Error("disabled");
  if (!res.ok) throw new Error(`http-${res.status}`);
  return res.json();
}

async function pingApp(token) {
  return callApp("/ping", token);
}

/** Sends `url` to the app, with the site's cookies when it is one of SITES. */
async function sendToApp(url) {
  if (!isWebLink(url)) throw new Error("not-a-link");
  const token = await getToken();
  if (!token) throw new Error("not-paired");
  const site = siteOf(url);
  const body = { url };
  if (site) {
    body.cookies = await collectCookies(site);
    body.userAgent = navigator.userAgent;
  }
  return callApp("/add", token, body);
}
