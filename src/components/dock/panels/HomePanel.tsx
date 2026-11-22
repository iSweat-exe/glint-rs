import { useEffect, useRef, useState, type CSSProperties, type FormEvent } from "react";
import { chosenIds, home, homeError, pick, SAMPLE, SOURCE_NAME, stateText, type FoundBridge, type HomeDevice, type HomeStatus } from "../../widget-kit/home/api";
import { DeviceIcon, House, onColor, onInk } from "../../widget-kit/home/icons";
import { control, toggle, useHeld, useHomeDevices } from "../../widget-kit/home/useHome";
import { refreshPolls } from "../../widget-kit/usePoll";
import { isTauri } from "../../../lib/tauri";
import { log } from "../../../lib/log";
import { useLayout } from "../../../store/layout";
import type { WidgetItem } from "../../../store/layoutModel";
import s from "./homePanel.module.css";

/** More than the widget can show: the panel lists them all. */
const MAX_CHOSEN = 12;
/** The bridge accepts new apps for 30 s after its button is pressed. */
const PAIR_WINDOW = 45_000;
const PAIR_EVERY = 2_500;

const BROWSER_STATUS: HomeStatus = { ha: "http://homeassistant.local:8123", hue: { ip: "192.168.1.30", bridgeId: "001788fffe23a4b5", name: "Hue Bridge" } };

/**
 * Smart home panel: the chosen devices with their state, a switch and a
 * brightness slider each; "Manage" connects Home Assistant and Hue and picks
 * the devices the widget shows.
 */
export function HomePanel({ item }: { item: WidgetItem }) {
  // Settings are read live from the layout (the picker below changes them).
  const own = useLayout((l) => l.items.find((i): i is WidgetItem => i.kind === "widget" && i.instanceId === item.instanceId && i.widgetId === "smart-home"));
  const ids = chosenIds(own?.settings ?? {});
  const [status, setStatus] = useState<HomeStatus | null>(isTauri ? null : BROWSER_STATUS);
  const [manage, setManage] = useState<boolean | null>(null);

  useEffect(() => {
    if (isTauri) void home.status().then(setStatus).catch((e) => log.warn("smart home status", e));
  }, []);

  const connected = !!status && (!!status.ha || !!status.hue);
  // First open with nothing set up: start on the setup page.
  const managing = manage ?? (status !== null && (!connected || ids.length === 0));
  const services = status ? [status.ha && "Home Assistant", status.hue && status.hue.name].filter(Boolean).join(" · ") : "";

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <div>
          <h2 className={s.title}>Home</h2>
          <p className={s.sub}>{status === null ? "…" : services || "Not connected"} · local network only</p>
        </div>
        <button className={s.link} onClick={() => setManage(!managing)} disabled={status === null}>
          {managing ? "Done" : "Manage…"}
        </button>
      </header>
      {managing && status ? (
        <Manage status={status} onStatus={setStatus} ids={ids} own={own} />
      ) : (
        <Devices ids={ids} onManage={() => setManage(true)} />
      )}
    </div>
  );
}

// ---- the chosen devices ------------------------------------------------------

function Devices({ ids, onManage }: { ids: string[]; onManage: () => void }) {
  const poll = useHomeDevices(ids.length ? ids : null);
  const devices = useHeld(isTauri ? poll.data?.devices : SAMPLE);
  const [error, setError] = useState<string | null>(null);

  if (!ids.length && isTauri) {
    return (
      <p className={s.empty}>
        No devices chosen yet.{" "}
        <button className={s.inline} onClick={onManage}>
          Choose devices
        </button>
      </p>
    );
  }
  if (!devices) {
    return (
      <p className={s.empty}>
        {poll.error ? homeError(null, poll.error) : "Asking your devices…"}{" "}
        {poll.error && poll.retry && (
          <button className={s.inline} onClick={poll.retry}>
            Retry
          </button>
        )}
      </p>
    );
  }
  const rows = isTauri ? pick({ devices, errors: poll.data?.errors ?? [] }, ids) : devices;
  const fail = (m: string) => setError(m);

  return (
    <>
      {(poll.data?.errors ?? []).map((e) => (
        <p key={e.source} className={s.error} role="status">
          <strong>{SOURCE_NAME[e.source]}:</strong> {e.message}
        </p>
      ))}
      {poll.error && poll.data && (
        <p className={s.error} role="status">
          Couldn't refresh: {homeError(null, poll.error)}
        </p>
      )}
      {error && (
        <p className={s.error} role="alert">
          {error}
        </p>
      )}
      <ul className={s.list} aria-label="Devices">
        {rows.map((d) =>
          "missing" in d ? (
            <li key={d.id} className={`${s.row} ${s.dim}`}>
              <span className={s.disc}>
                <House size={15} />
              </span>
              <span className={s.main}>
                <span className={s.label}>
                  <span className={s.name}>{d.id.replace(/^(ha|hue):/, "")}</span>
                  <span className={s.value}>Missing</span>
                </span>
                <span className={s.note}>No longer in {SOURCE_NAME[d.id.startsWith("hue:") ? "hue" : "ha"]}. Choose it again in Manage.</span>
              </span>
            </li>
          ) : (
            <li key={d.id}>
              <DeviceRow d={d} onToggle={() => toggle(d, poll.retry, fail)} onBrightness={(v) => control(d.id, { brightness: v }, poll.retry, fail)} />
            </li>
          ),
        )}
      </ul>
    </>
  );
}

function DeviceRow({ d, onToggle, onBrightness }: { d: HomeDevice; onToggle: () => void; onBrightness: (v: number) => void }) {
  const on = d.on === true && d.reachable;
  const canSwitch = d.controllable && d.reachable;
  const level = on ? (d.brightness ?? 100) : 0;
  const style = on ? ({ "--home-on": onColor(d.kind), "--home-ink": onInk(d.kind) } as CSSProperties) : undefined;
  return (
    <div className={`${s.row} ${d.reachable ? "" : s.dim}`}>
      {canSwitch ? (
        <button className={`${s.disc} ${on ? s.on : ""}`} style={style} onClick={onToggle} aria-pressed={on} aria-label={`${on ? "Turn off" : "Turn on"} ${d.name}`} title={on ? "Turn off" : "Turn on"}>
          <DeviceIcon kind={d.kind} size={15} />
        </button>
      ) : (
        <span className={`${s.disc} ${on ? s.on : ""}`} style={style}>
          <DeviceIcon kind={d.kind} size={15} />
        </span>
      )}
      <div className={s.main}>
        <div className={s.label}>
          <span className={s.name}>{d.name}</span>
          <span className={`${s.value} tnum`}>{stateText(d)}</span>
        </div>
        {d.dimmable && canSwitch ? (
          <input
            className={s.range}
            type="range"
            min={0}
            max={100}
            step={1}
            value={level}
            aria-label={`${d.name} brightness`}
            style={{ "--p": `${level}%` } as CSSProperties}
            onChange={(e) => onBrightness(Number(e.target.value))}
          />
        ) : (
          <span className={s.note}>{SOURCE_NAME[d.source]}</span>
        )}
      </div>
    </div>
  );
}

// ---- setup -------------------------------------------------------------------

function Manage({ status, onStatus, ids, own }: { status: HomeStatus; onStatus: (s: HomeStatus) => void; ids: string[]; own: WidgetItem | undefined }) {
  const changed = (st: HomeStatus) => {
    onStatus(st);
    // Readings made with the old connection must not linger (or come back next launch).
    refreshPolls();
  };
  return (
    <div className={s.scroll}>
      <HaSection status={status} onStatus={changed} />
      <HueSection status={status} onStatus={changed} />
      {(status.ha || status.hue) && <Picker ids={ids} own={own} />}
    </div>
  );
}

function HaSection({ status, onStatus }: { status: HomeStatus; onStatus: (s: HomeStatus) => void }) {
  const [url, setUrl] = useState(status.ha ?? "");
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (!isTauri) return;
    setBusy(true);
    setError(null);
    home
      .connectHa(url, token)
      .then((st) => {
        setToken("");
        onStatus(st);
      })
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(false));
  };

  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3 className={s.sectionTitle}>Home Assistant</h3>
        {status.ha && <Forget onForget={() => home.forget("ha").then(onStatus)} label="Disconnect" />}
      </div>
      {status.ha && <p className={s.ok}>Connected to {status.ha}</p>}
      <form className={s.form} onSubmit={submit}>
        <input className={s.input} value={url} onChange={(e) => setUrl(e.target.value)} placeholder="http://homeassistant.local:8123" aria-label="Home Assistant address" spellCheck={false} />
        <input
          className={s.input}
          type="password"
          value={token}
          onChange={(e) => setToken(e.target.value)}
          placeholder={status.ha ? "Token saved · paste a new one to replace it" : "Long-lived access token"}
          aria-label="Long-lived access token"
          autoComplete="off"
        />
        <button className={s.primary} type="submit" disabled={busy || !url.trim() || (!token.trim() && !status.ha)}>
          {busy ? "Connecting…" : status.ha ? "Save" : "Connect"}
        </button>
      </form>
      {error && <p className={s.error}>{error}</p>}
      <p className={s.hint}>Create the token in Home Assistant: your profile › Security › Long-lived access tokens. It is kept in the Windows Credential Manager and only sent to this address.</p>
    </section>
  );
}

function HueSection({ status, onStatus }: { status: HomeStatus; onStatus: (s: HomeStatus) => void }) {
  const [found, setFound] = useState<FoundBridge[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [ip, setIp] = useState("");
  const [pairing, setPairing] = useState<{ ip: string; until: number } | null>(null);
  const [, tick] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const run = useRef(0);

  // Stop any pairing loop when the panel closes.
  useEffect(() => () => void run.current++, []);
  useEffect(() => {
    if (!pairing) return;
    const t = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(t);
  }, [pairing]);

  const search = () => {
    if (!isTauri) return;
    setSearching(true);
    setError(null);
    home
      .discoverHue()
      .then((b) => {
        setFound(b);
        if (b.length === 1 && !ip) setIp(b[0]!.ip);
      })
      .catch((e) => setError(String(e)))
      .finally(() => setSearching(false));
  };

  const pair = async (address: string) => {
    if (!isTauri) return;
    const me = ++run.current;
    const until = Date.now() + PAIR_WINDOW;
    setError(null);
    setPairing({ ip: address, until });
    while (run.current === me && Date.now() < until) {
      try {
        onStatus(await home.pairHue(address));
        setPairing(null);
        return;
      } catch (e) {
        if (String(e) !== "press") {
          if (run.current === me) setError(String(e));
          setPairing(null);
          return;
        }
      }
      await new Promise((r) => setTimeout(r, PAIR_EVERY));
    }
    if (run.current === me) {
      setPairing(null);
      setError("The bridge's button wasn't pressed in time. Try again.");
    }
  };

  const cancel = () => {
    run.current++;
    setPairing(null);
  };

  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3 className={s.sectionTitle}>Philips Hue</h3>
        {status.hue && <Forget onForget={() => home.forget("hue").then(onStatus)} label="Unpair" />}
      </div>
      {status.hue && (
        <p className={s.ok}>
          Paired with {status.hue.name} at {status.hue.ip}
        </p>
      )}
      {pairing ? (
        <div className={s.pairing} role="status">
          <span className={s.pulse} aria-hidden />
          <span>
            Press the round button on the bridge at {pairing.ip} · {Math.max(0, Math.ceil((pairing.until - Date.now()) / 1000))} s
          </span>
          <button className={s.inline} onClick={cancel}>
            Cancel
          </button>
        </div>
      ) : (
        <>
          <div className={s.form}>
            <button className={s.secondary} onClick={search} disabled={searching}>
              {searching ? "Searching…" : "Find bridges"}
            </button>
            <input className={s.input} value={ip} onChange={(e) => setIp(e.target.value)} placeholder="Bridge IP, like 192.168.1.30" aria-label="Bridge IP address" spellCheck={false} />
            <button className={s.primary} onClick={() => void pair(ip.trim())} disabled={!ip.trim()}>
              {status.hue ? "Pair again" : "Pair"}
            </button>
          </div>
          {found && found.length === 0 && <p className={s.hint}>No bridge answered. Check it's on the same network, or type its IP (shown in the Hue app › Settings › Bridges).</p>}
          {found && found.length > 0 && (
            <ul className={s.found}>
              {found.map((b) => (
                <li key={b.ip}>
                  <button className={s.foundItem} onClick={() => setIp(b.ip)} aria-pressed={ip === b.ip}>
                    {b.name} <span className="tnum">{b.ip}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
      {error && <p className={s.error}>{homeError("hue", error)}</p>}
      <p className={s.hint}>Glint talks to the bridge directly over HTTPS and remembers its certificate when you pair, so another device can't pose as it later.</p>
    </section>
  );
}

function Forget({ onForget, label }: { onForget: () => Promise<unknown>; label: string }) {
  return (
    <button className={s.link} onClick={() => void onForget().catch((e) => log.warn("smart home forget", e))}>
      {label}
    </button>
  );
}

function Picker({ ids, own }: { ids: string[]; own: WidgetItem | undefined }) {
  const poll = useHomeDevices(isTauri ? "all" : null);
  const all = isTauri ? poll.data?.devices : SAMPLE;
  const setSettings = useLayout((l) => l.setWidgetSettings);

  const flip = (id: string) => {
    if (!own) return;
    const next = ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id].slice(0, MAX_CHOSEN);
    setSettings(own.instanceId, { devices: next });
  };

  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3 className={s.sectionTitle}>Devices</h3>
        <span className={s.count}>
          {ids.length}/{MAX_CHOSEN}
        </span>
      </div>
      {!own && <p className={s.hint}>Add a Smart Home widget to the dock on its own to choose its devices.</p>}
      {poll.data?.errors.map((e) => (
        <p key={e.source} className={s.error}>
          <strong>{SOURCE_NAME[e.source]}:</strong> {e.message}
        </p>
      ))}
      {!all && <p className={s.hint}>{poll.error ? homeError(null, poll.error) : "Asking your devices…"}</p>}
      {all && all.length === 0 && <p className={s.hint}>No lights, plugs or sensors found.</p>}
      {all && all.length > 0 && (
        <ul className={s.pick} aria-label="Choose devices">
          {all.map((d) => {
            const at = ids.indexOf(d.id);
            return (
              <li key={d.id}>
                <label className={s.pickRow}>
                  <input type="checkbox" checked={at >= 0} disabled={!own || (at < 0 && ids.length >= MAX_CHOSEN)} onChange={() => flip(d.id)} />
                  <DeviceIcon kind={d.kind} size={14} />
                  <span className={s.name}>{d.name}</span>
                  <span className={s.tag}>{d.source === "ha" ? "HA" : "Hue"}</span>
                  <span className={`${s.value} tnum`}>{at >= 0 ? `#${at + 1}` : stateText(d)}</span>
                </label>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
