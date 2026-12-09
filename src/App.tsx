import { useCallback, useEffect, useRef, useState } from "react";
import { readText } from "@tauri-apps/plugin-clipboard-manager";
import { api, events } from "./lib/api";
import { extractUrls } from "./lib/format";
import type { Item, Preset, Settings, UpdateStatus } from "./lib/types";
import { dictionaries, LangContext } from "./i18n";
import UrlInput from "./components/UrlInput";
import QueueList from "./components/QueueList";
import SettingsDialog from "./components/SettingsDialog";
import SetupDialog from "./components/SetupDialog";
import UpdatesDialog from "./components/UpdatesDialog";

export default function App() {
  const [items, setItems] = useState<Item[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [binariesReady, setBinariesReady] = useState(true);
  const [showSettings, setShowSettings] = useState(false);
  const [updates, setUpdates] = useState<UpdateStatus | null>(null);
  const [showUpdates, setShowUpdates] = useState(false);
  const [urlText, setUrlText] = useState("");
  const lastClipboard = useRef<string>("");

  useEffect(() => {
    // Listen first, then read the snapshot, so no update falls in between.
    const unlisten = [
      events.onQueue(setItems),
      events.onProgress((p) =>
        setItems((prev) => prev.map((it) => (it.id === p.id ? { ...it, ...p } : it))),
      ),
      events.onUpdates(setUpdates),
    ];
    Promise.all(unlisten)
      .then(() => api.snapshot())
      .then((s) => {
        setItems(s.items);
        setSettings(s.settings);
        setBinariesReady(s.binariesReady);
      });
    Promise.all(unlisten)
      .then(() => api.updateStatus())
      .then(setUpdates);
    return () => unlisten.forEach((u) => u.then((f) => f()));
  }, []);

  // When the window gets focus, offer a freshly copied link in the URL box.
  const itemsRef = useRef(items);
  itemsRef.current = items;
  useEffect(() => {
    if (!settings?.watchClipboard) return;
    const onFocus = async () => {
      let text = "";
      try {
        text = (await readText()) ?? "";
      } catch {
        return; // clipboard is empty or holds non-text data
      }
      if (!text || text === lastClipboard.current) return;
      lastClipboard.current = text;
      const known = new Set(itemsRef.current.map((i) => i.url));
      const fresh = extractUrls(text).filter((u) => !known.has(u));
      if (fresh.length === 0) return;
      setUrlText((cur) => {
        const existing = new Set(extractUrls(cur));
        const add = fresh.filter((u) => !existing.has(u));
        if (add.length === 0) return cur;
        return [cur.trim(), ...add].filter(Boolean).join("\n");
      });
    };
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, [settings?.watchClipboard]);

  const add = useCallback(
    async (folder: string, preset: Preset) => {
      const urls = extractUrls(urlText);
      if (urls.length === 0 || !settings) return;
      await api.addUrls(urls, folder, preset);
      setSettings({ ...settings, defaultFolder: folder, preset });
      setUrlText("");
    },
    [urlText, settings],
  );

  const saveSettings = async (next: Settings) => {
    setSettings(await api.saveSettings(next));
  };

  if (!settings) return null;
  const t = dictionaries[settings.language];
  const app = updates?.app;
  const hasUpdate =
    !!updates && (updates.app.available || updates.ytdlp.available || updates.ffmpeg.available);

  return (
    <LangContext.Provider value={t}>
      <div className="app">
        <header className="header">
          <h1>{t.appTitle}</h1>
          <div className="header-actions">
            <button
              className="btn ghost"
              onClick={() =>
                saveSettings({ ...settings, language: settings.language === "th" ? "en" : "th" })
              }
              title={t.language}
            >
              {settings.language === "th" ? "EN" : "ไทย"}
            </button>
            <button
              className="btn ghost"
              onClick={() => setShowUpdates(true)}
              title={hasUpdate ? t.updatesAvailable : t.updates}
            >
              ⟳ {t.updates}
              {hasUpdate && <span className="dot" aria-label={t.updatesAvailable} />}
            </button>
            <button className="btn ghost" onClick={() => setShowSettings(true)}>
              ⚙ {t.settings}
            </button>
          </div>
        </header>

        {app?.available && app.latest && (
          <div className="update-banner">
            <span>{app.ready ? t.bannerReady(app.latest) : t.bannerAvailable(app.latest)}</span>
            {app.ready && (
              <button className="btn small primary" onClick={() => api.installAppUpdate().catch(() => setShowUpdates(true))}>
                {t.installRestart}
              </button>
            )}
            <button className="btn small" onClick={() => setShowUpdates(true)}>
              {t.details}
            </button>
          </div>
        )}

        <UrlInput
          text={urlText}
          onTextChange={setUrlText}
          folder={settings.defaultFolder}
          preset={settings.preset}
          onAdd={add}
        />

        <QueueList items={items} onItemsChange={setItems} />
      </div>

      {showSettings && (
        <SettingsDialog
          settings={settings}
          onSave={saveSettings}
          onClose={() => setShowSettings(false)}
        />
      )}
      {showUpdates && updates && (
        <UpdatesDialog
          status={updates}
          settings={settings}
          onSave={saveSettings}
          onClose={() => setShowUpdates(false)}
        />
      )}
      {!binariesReady && <SetupDialog onDone={() => setBinariesReady(true)} />}
    </LangContext.Provider>
  );
}
