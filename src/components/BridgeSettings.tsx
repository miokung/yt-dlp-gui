import { useEffect, useState } from "react";
import { useT } from "../i18n";
import { api } from "../lib/api";
import type { BridgeInfo } from "../lib/types";

const SITE_NAMES = { facebook: "Facebook", instagram: "Instagram", tiktok: "TikTok", x: "X" };

interface Props {
  enabled: boolean;
  token: string;
  onEnabledChange: (on: boolean) => void;
  onTokenChange: (token: string) => void;
}

/** The "Browser extension" part of the settings dialog. */
export default function BridgeSettings({ enabled, token, onEnabledChange, onTokenChange }: Props) {
  const t = useT();
  const [info, setInfo] = useState<BridgeInfo | null>(null);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState("");

  const refresh = () => api.bridgeInfo().then(setInfo).catch(() => {});
  useEffect(() => {
    refresh();
  }, []);

  const copy = async () => {
    await navigator.clipboard.writeText(token);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  const newCode = async () => onTokenChange((await api.newBridgeToken()).bridgeToken);

  const forget = async () => {
    await api.forgetBrowserLogins();
    refresh();
  };

  const openFolder = () => api.openExtensionFolder().catch((e) => setError(String(e)));

  const state = !info
    ? ""
    : info.error
      ? t.bridgeError(info.error)
      : info.running
        ? t.bridgeRunning(info.port)
        : t.bridgeStopped;

  return (
    <fieldset className="bridge">
      <legend>{t.bridgeTitle}</legend>
      <small className="muted">{t.bridgeHelp}</small>

      <label className="check">
        <input type="checkbox" checked={enabled} onChange={(e) => onEnabledChange(e.target.checked)} />
        {t.bridgeEnabled}
      </label>
      {state && <small className={info?.error ? "error" : "muted"}>{state}</small>}

      <div className="field">
        <span>{t.pairingCode}</span>
        <div className="token-row">
          <code className="token">{token}</code>
          <button className="btn small" onClick={copy}>
            {copied ? t.copied : t.copy}
          </button>
          <button className="btn small ghost" onClick={newCode}>
            {t.newCode}
          </button>
        </div>
      </div>

      <div className="field">
        <span>{t.savedLogins}</span>
        <div className="token-row">
          <span className="muted">
            {info && info.savedLogins.length > 0
              ? info.savedLogins.map((s) => SITE_NAMES[s]).join(", ")
              : t.noSavedLogins}
          </span>
          {info && info.savedLogins.length > 0 && (
            <button className="btn small ghost" onClick={forget}>
              {t.forgetLogins}
            </button>
          )}
        </div>
      </div>

      <small className="muted">{t.installSteps}</small>
      <button className="btn small" onClick={openFolder}>
        {t.openExtensionFolder}
      </button>
      {error && <small className="error">{error}</small>}
    </fieldset>
  );
}
