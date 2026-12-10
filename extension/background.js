// Chrome runs this as a service worker; Firefox loads common.js first itself.
if (typeof sendToApp === "undefined") importScripts("common.js");

const MENU_ID = "send-to-yt-dlp-gui";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "Download with yt-dlp GUI",
    contexts: ["page", "link", "video"],
  });
});

function flash(tabId, ok) {
  const opts = tabId == null ? {} : { tabId };
  chrome.action.setBadgeBackgroundColor({ ...opts, color: ok ? "#16a34a" : "#dc2626" });
  chrome.action.setBadgeText({ ...opts, text: ok ? "✓" : "!" });
  setTimeout(() => chrome.action.setBadgeText({ ...opts, text: "" }), 4000);
}

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID) return;
  // A video element's source is usually a temporary blob or CDN address,
  // so a right-click on the video sends the page instead.
  const url = info.linkUrl || info.pageUrl || (tab && tab.url);
  try {
    await sendToApp(url);
    flash(tab && tab.id, true);
  } catch (e) {
    console.warn("yt-dlp GUI:", e.message);
    flash(tab && tab.id, false);
    // Not paired yet: open the popup's page so the user can paste the code.
    if (e.message === "not-paired") chrome.tabs.create({ url: chrome.runtime.getURL("popup.html") });
  }
});
