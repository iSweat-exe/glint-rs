/**
 * Settings › General › Configuration: export the setup to a `.glint` file,
 * import one (summary, then confirm), and put back the configuration the
 * last import replaced.
 */
import { useEffect, useState } from "react";
import { applyConfig, exportConfig, loadBackup, readConfig, restoreBackup, type ImportPlan } from "../../lib/configTransfer";
import { describe } from "../../lib/log";
import s from "./SettingsPanel.module.css";

const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

const dateOf = (iso: string | undefined) => {
  const d = iso ? new Date(iso) : null;
  return d && !Number.isNaN(d.getTime()) ? d.toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }) : null;
};

type Status = { text: string; error?: boolean } | null;

function Summary({ plan, onCancel, onConfirm, busy }: { plan: ImportPlan; onCancel: () => void; onConfirm: () => void; busy: boolean }) {
  const sum = plan.result.summary;
  const when = dateOf(sum.exportedAt);
  const contents = [plural(sum.widgets, "widget"), plural(sum.apps, "app"), sum.folders ? plural(sum.folders, "folder") : null].filter(Boolean).join(", ");
  return (
    <div className={s.consent} role="group" aria-labelledby="config-import-title">
      <p id="config-import-title" className={s.consentTitle}>
        Replace your current configuration?
      </p>
      <ul className={s.consentList}>
        <li>
          {contents}, with the look and preferences saved in the file
          {when ? ` (exported ${when}${sum.app ? ` from Glint ${sum.app}` : ""})` : ""}.
        </li>
        {sum.unavailable.length > 0 && <li>Left out, not in this version of Glint: {sum.unavailable.join(", ")}.</li>}
        {sum.skipped > 0 && <li>{plural(sum.skipped, "damaged entry", "damaged entries")} left out.</li>}
        {plan.missing.length > 0 && (
          <li>
            Keys never leave a PC. Enter them again in the widget&apos;s settings:{" "}
            {plan.missing.map((k) => `${k.widget} (${k.label})`).join(", ")}.
          </li>
        )}
        {plan.claudeNeedsConnect && <li>Claude usage stays local until you connect in Settings › General › Claude on this PC.</li>}
        <li>Your current configuration is saved first: Restore puts it back.</li>
      </ul>
      <div className={s.consentActions}>
        <button className={s.secondary} onClick={onCancel} disabled={busy}>
          Cancel
        </button>
        <button className={s.primary} onClick={onConfirm} disabled={busy}>
          Replace
        </button>
      </div>
    </div>
  );
}

export function ConfigSection() {
  const [plan, setPlan] = useState<ImportPlan | null>(null);
  const [status, setStatus] = useState<Status>(null);
  const [busy, setBusy] = useState(false);
  const [backupAt, setBackupAt] = useState<string | null>(null);

  const refreshBackup = () => void loadBackup().then((b) => setBackupAt(b?.savedAt ?? null));
  useEffect(refreshBackup, []);

  const run = async (job: () => Promise<void>) => {
    setBusy(true);
    try {
      await job();
    } catch (e) {
      setStatus({ text: e instanceof Error ? e.message : describe(e), error: true });
    } finally {
      setBusy(false);
    }
  };

  const onExport = () =>
    run(async () => {
      const path = await exportConfig();
      if (path !== null) setStatus({ text: path ? `Saved to ${path}` : "Configuration downloaded" });
    });

  const onImport = () =>
    run(async () => {
      setPlan(null);
      const next = await readConfig();
      if (!next) return;
      setStatus(null);
      setPlan(next);
    });

  const onConfirm = () =>
    run(async () => {
      if (!plan) return;
      await applyConfig(plan);
      setPlan(null);
      setStatus({ text: "Configuration imported" });
      refreshBackup();
    });

  const onRestore = () =>
    run(async () => {
      if (await restoreBackup()) setStatus({ text: "Previous configuration restored" });
      refreshBackup();
    });

  const restoredWhen = dateOf(backupAt ?? undefined);

  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3>Configuration</h3>
      </div>
      <div className={s.card}>
        <div className={s.row}>
          <span>
            Export
            <small className={status?.error ? s.err : undefined} title={status?.text}>
              {status?.text ?? "Your dock, widgets, look and preferences, in one file"}
            </small>
          </span>
          <button className={s.secondary} disabled={busy} onClick={() => void onExport()}>
            Export…
          </button>
        </div>
        <div className={s.row}>
          <span>
            Import
            <small>Replaces this dock with the one in a .glint file</small>
          </span>
          <button className={s.secondary} disabled={busy} onClick={() => void onImport()}>
            Import…
          </button>
        </div>
        {plan && <Summary plan={plan} busy={busy} onCancel={() => setPlan(null)} onConfirm={() => void onConfirm()} />}
        {backupAt && !plan && (
          <div className={s.row}>
            <span>
              Before the last import
              <small>{restoredWhen ? `Saved ${restoredWhen}` : "Saved on this PC"}</small>
            </span>
            <button className={s.secondary} disabled={busy} onClick={() => void onRestore()}>
              Restore
            </button>
          </div>
        )}
      </div>
      <p className={s.hint}>
        API keys, private calendar links and the Claude connection never go in the file: they stay on this PC. The file includes your weather location and app
        paths, so share it only with people you trust.
      </p>
    </section>
  );
}
