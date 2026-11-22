/**
 * Settings › General › Configuration: export the setup to a `.glint` file,
 * import one (summary, then confirm), and put back the configuration the
 * last import replaced.
 */
import { useEffect, useState } from "react";
import { applyConfig, exportConfig, loadBackup, readConfig, restoreBackup, type ImportPlan } from "../../lib/configTransfer";
import { describe } from "../../lib/log";
import s from "./SettingsPanel.module.css";
import { fmt, messages } from "../../i18n";
import { dateTime, list } from "../../i18n/intl";

const dateOf = (iso: string | undefined) => {
  const d = iso ? new Date(iso) : null;
  return d && !Number.isNaN(d.getTime()) ? dateTime(d, { dateStyle: "medium", timeStyle: "short" }) : null;
};

type Status = { text: string; error?: boolean } | null;

function Summary({ plan, onCancel, onConfirm, busy }: { plan: ImportPlan; onCancel: () => void; onConfirm: () => void; busy: boolean }) {
  const sum = plan.result.summary;
  const when = dateOf(sum.exportedAt);
  const t = messages().config;
  const contents = fmt(sum.folders ? t.contentsFolders : t.contents, { widgets: sum.widgets, apps: sum.apps, folders: sum.folders });
  return (
    <div className={s.consent} role="group" aria-labelledby="config-import-title">
      <p id="config-import-title" className={s.consentTitle}>
        {t.replaceTitle}
      </p>
      <ul className={s.consentList}>
        <li>{when ? fmt(sum.app ? t.withLookWhenApp : t.withLookWhen, { contents, when, app: sum.app ?? "" }) : fmt(t.withLook, { contents })}</li>
        {sum.unavailable.length > 0 && <li>{fmt(t.unavailable, { list: list(sum.unavailable) })}</li>}
        {sum.skipped > 0 && <li>{fmt(t.skipped, { n: sum.skipped })}</li>}
        {plan.missing.length > 0 && <li>{fmt(t.missingKeys, { list: list(plan.missing.map((k) => `${k.widget} (${k.label})`)) })}</li>}
        {plan.claudeNeedsConnect && <li>{t.claudeConnect}</li>}
        <li>{t.backupFirst}</li>
      </ul>
      <div className={s.consentActions}>
        <button className={s.secondary} onClick={onCancel} disabled={busy}>
          {messages().common.cancel}
        </button>
        <button className={s.primary} onClick={onConfirm} disabled={busy}>
          {t.replace}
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
      if (path !== null) setStatus({ text: path ? fmt(messages().config.savedTo, { path }) : messages().config.downloaded });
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
      setStatus({ text: messages().config.imported });
      refreshBackup();
    });

  const onRestore = () =>
    run(async () => {
      if (await restoreBackup()) setStatus({ text: messages().config.restored });
      refreshBackup();
    });

  const restoredWhen = dateOf(backupAt ?? undefined);
  const t = messages().config;

  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3>{t.title}</h3>
      </div>
      <div className={s.card}>
        <div className={s.row}>
          <span>
            {t.export}
            <small className={status?.error ? s.err : undefined} title={status?.text}>
              {status?.text ?? t.exportHint}
            </small>
          </span>
          <button className={s.secondary} disabled={busy} onClick={() => void onExport()}>
            {t.exportButton}
          </button>
        </div>
        <div className={s.row}>
          <span>
            {t.import}
            <small>{t.importHint}</small>
          </span>
          <button className={s.secondary} disabled={busy} onClick={() => void onImport()}>
            {t.importButton}
          </button>
        </div>
        {plan && <Summary plan={plan} busy={busy} onCancel={() => setPlan(null)} onConfirm={() => void onConfirm()} />}
        {backupAt && !plan && (
          <div className={s.row}>
            <span>
              {t.beforeImport}
              <small>{restoredWhen ? fmt(t.savedWhen, { when: restoredWhen }) : t.savedHere}</small>
            </span>
            <button className={s.secondary} disabled={busy} onClick={() => void onRestore()}>
              {t.restore}
            </button>
          </div>
        )}
      </div>
      <p className={s.hint}>
        {t.hint}
      </p>
    </section>
  );
}
