const TEXT = {
  th: {
    send: "ส่งไปโหลดในแอพ",
    sending: "กำลังส่ง...",
    sent: "เพิ่มเข้าคิวแล้ว",
    sentLogin: (site) => `เพิ่มเข้าคิวแล้ว พร้อมส่งการล็อกอิน ${site} ไปให้แอพ`,
    loginNote: (site) => `จะส่ง cookies ของ ${site} (การล็อกอินของคุณ) ไปให้แอพในเครื่องนี้ด้วย เพื่อโหลดวิดีโอที่ต้องล็อกอินหรือติดระบบกันบอท`,
    notALink: "หน้านี้ส่งไม่ได้ เปิดหน้าวิดีโอก่อน",
    pairHelp: "เปิดแอพ yt-dlp GUI → ตั้งค่า → Browser extension แล้วคัดลอกรหัสจับคู่มาวางตรงนี้",
    tokenPlaceholder: "รหัสจับคู่",
    pair: "จับคู่",
    paired: "จับคู่แล้ว",
    showPair: "เปลี่ยนรหัสจับคู่",
    hidePair: "กลับ",
    needPermission: "ต้องอนุญาตให้อ่าน cookies ของเว็บนี้ก่อน",
    errors: {
      "app-offline": "ติดต่อแอพไม่ได้ เปิดแอพ yt-dlp GUI ก่อน",
      "wrong-token": "รหัสจับคู่ไม่ถูกต้อง คัดลอกจากแอพมาใหม่",
      disabled: "แอพปิดการรับลิงก์จาก browser อยู่ (ตั้งค่า → Browser extension)",
      "not-paired": "ยังไม่ได้จับคู่กับแอพ",
    },
  },
  en: {
    send: "Send to the app",
    sending: "Sending...",
    sent: "Added to the queue",
    sentLogin: (site) => `Added to the queue, with your ${site} login`,
    loginNote: (site) => `Your ${site} cookies (your login) are sent to the app on this computer, so it can download videos that need a login or are blocked as bots.`,
    notALink: "This page cannot be sent. Open a video page first.",
    pairHelp: "Open yt-dlp GUI → Settings → Browser extension, copy the pairing code and paste it here.",
    tokenPlaceholder: "Pairing code",
    pair: "Pair",
    paired: "Paired",
    showPair: "Change pairing code",
    hidePair: "Back",
    needPermission: "Allow reading this site's cookies first",
    errors: {
      "app-offline": "Cannot reach the app. Start yt-dlp GUI first.",
      "wrong-token": "Wrong pairing code. Copy it from the app again.",
      disabled: "The app is not accepting links from the browser (Settings → Browser extension).",
      "not-paired": "Not paired with the app yet.",
    },
  },
};
const t = (navigator.language || "en").toLowerCase().startsWith("th") ? TEXT.th : TEXT.en;
const $ = (id) => document.getElementById(id);
const errorText = (e) => t.errors[e.message] || e.message;

function setStatus(el, text, kind) {
  el.textContent = text;
  el.className = `status ${kind || ""}`;
}

let pageUrl = "";

async function showSend() {
  $("pair-view").hidden = true;
  $("send-view").hidden = false;
  $("toggle-pair").textContent = t.showPair;
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  pageUrl = (tab && tab.url) || "";
  $("page-url").textContent = pageUrl;
  $("send").textContent = t.send;
  $("send").disabled = !isWebLink(pageUrl);
  if (!isWebLink(pageUrl)) setStatus($("status"), t.notALink);
  const site = siteOf(pageUrl);
  $("site-note").hidden = !site;
  if (site) $("site-note").textContent = t.loginNote(site.name);
}

function showPair() {
  $("send-view").hidden = true;
  $("pair-view").hidden = false;
  $("toggle-pair").textContent = t.hidePair;
  $("pair-help").textContent = t.pairHelp;
  $("token").placeholder = t.tokenPlaceholder;
  $("pair").textContent = t.pair;
}

$("send").addEventListener("click", async () => {
  const site = siteOf(pageUrl);
  // Firefox may leave host permissions for the user to grant.
  if (site) {
    const origins = cookieOrigins(site);
    if (!(await chrome.permissions.contains({ origins })) && !(await chrome.permissions.request({ origins }))) {
      setStatus($("status"), t.needPermission, "err");
      return;
    }
  }
  $("send").disabled = true;
  setStatus($("status"), t.sending);
  try {
    const res = await sendToApp(pageUrl);
    setStatus($("status"), res.loginSaved && site ? t.sentLogin(site.name) : t.sent, "ok");
  } catch (e) {
    setStatus($("status"), errorText(e), "err");
    if (e.message === "not-paired" || e.message === "wrong-token") showPair();
  } finally {
    $("send").disabled = false;
  }
});

$("pair").addEventListener("click", async () => {
  const token = $("token").value.trim();
  if (!token) return;
  $("pair").disabled = true;
  try {
    await pingApp(token);
    await chrome.storage.local.set({ token });
    setStatus($("pair-status"), t.paired, "ok");
    setTimeout(showSend, 600);
  } catch (e) {
    setStatus($("pair-status"), errorText(e), "err");
  } finally {
    $("pair").disabled = false;
  }
});

$("toggle-pair").addEventListener("click", (e) => {
  e.preventDefault();
  if ($("pair-view").hidden) showPair();
  else showSend();
});

getToken().then((token) => (token ? showSend() : showPair()));
