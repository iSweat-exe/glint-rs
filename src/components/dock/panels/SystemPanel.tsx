import type { ProcessRow } from "../../../data/types";
import { useWidgetData } from "../../../data/useWidgetData";
import { TipText } from "../../widget-kit/ChartTip";
import { bytes, hm, speed } from "../../widget-kit/format";
import { useHistory } from "../../widget-kit/Meter";
import { Sparkline } from "../../widget-kit/Sparkline";
import { AppImage } from "../AppIcon";
import s from "./panels.module.css";

const size = (n: number) => {
  const b = bytes(n);
  return `${b.value} ${b.unit}`;
};

/**
 * The PC at a glance: CPU and memory with their last minute, disk, network,
 * temperature and battery, and the apps using the most CPU and memory.
 */
export function SystemPanel() {
  const { data } = useWidgetData("system", { interval: 1000 });
  const { data: procs } = useWidgetData("processes", { interval: 2000 });
  const cpuHist = useHistory(data?.cpu, 60);
  const ramHist = useHistory(data?.memory?.percent, 60);
  const netHist = useHistory(data?.net ? data.net.down + data.net.up : null, 60);
  const gpuHist = useHistory(data?.gpu?.load, 60);
  const gpu = data?.gpu ?? null;

  const bat = data?.battery?.present ? data.battery : null;
  const disk = data?.disk ?? null;

  return (
    <div className={`${s.panel} ${s.system}`}>
      <section className={s.meters}>
        <MeterCard label="CPU" value={data ? `${Math.round(data.cpu)}%` : "—"} sub={data?.temp ? `${Math.round(data.temp)}°C` : "Processor load"} hist={cpuHist} max={100} color="var(--sys-blue)" fmt={(v) => `${Math.round(v)}%`} />
        {gpu && (
          <MeterCard
            label="GPU"
            value={`${Math.round(gpu.load)}%`}
            sub={[gpu.memoryUsed != null ? `${size(gpu.memoryUsed)} of ${size(gpu.memoryTotal)}` : gpu.name, gpu.temp != null ? `${Math.round(gpu.temp)}°C` : null].filter(Boolean).join(" · ")}
            hist={gpuHist}
            max={100}
            color="var(--sys-orange)"
            fmt={(v) => `${Math.round(v)}%`}
            title={gpu.name}
          />
        )}
        <MeterCard
          label="Memory"
          value={data?.memory ? `${Math.round(data.memory.percent)}%` : "—"}
          sub={data?.memory ? `${size(data.memory.used)} of ${size(data.memory.total)}` : "—"}
          hist={ramHist}
          max={100}
          color="var(--sys-purple)"
          fmt={(v) => `${Math.round(v)}%`}
        />
        <MeterCard
          label="Network"
          value={data?.net ? speed(data.net.down) : "—"}
          sub={data?.net ? `↑ ${speed(data.net.up)}` : "No adapter"}
          hist={netHist}
          max={Math.max(1, ...netHist) * 1.1}
          color="var(--sys-green)"
          fmt={speed}
        />
        <div className={s.meterCard}>
          <span className={s.meterLabel}>{disk ? `Disk ${disk.drive}` : "Disk"}</span>
          <strong className="tnum">{disk ? `${size(disk.free)} free` : "—"}</strong>
          {disk && (
            <>
              <span className={s.bar}>
                <span style={{ width: `${((disk.total - disk.free) / disk.total) * 100}%`, background: (disk.total - disk.free) / disk.total > 0.9 ? "var(--sys-red)" : "var(--sys-orange)" }} />
              </span>
              <span className={s.muted}>
                {size(disk.total - disk.free)} used of {size(disk.total)}
              </span>
            </>
          )}
        </div>
        {bat && (
          <div className={s.meterCard}>
            <span className={s.meterLabel}>Battery</span>
            <strong className="tnum">{bat.percent === null ? "—" : `${Math.round(bat.percent)}%`}</strong>
            <span className={s.bar}>
              <span style={{ width: `${bat.percent ?? 0}%`, background: bat.charging ? "var(--sys-green)" : (bat.percent ?? 100) <= 20 ? "var(--sys-red)" : "var(--sys-green)" }} />
            </span>
            <span className={s.muted}>
              {bat.charging ? "Charging" : bat.acOnline ? "Plugged in" : bat.secondsLeft ? `${hm(bat.secondsLeft)} left` : "On battery"}
              {bat.saver ? " · Saver on" : ""}
            </span>
          </div>
        )}
      </section>

      <section className={s.procs}>
        <ProcList title="Using the most CPU" rows={procs?.ready ? procs.cpu : []} format={(v) => `${v.toFixed(1)}%`} total={100} empty={procs ? "Measuring…" : "Runs in the Glint app."} />
        <ProcList title="Using the most memory" rows={procs?.ram ?? []} format={size} total={data?.memory?.total ?? 0} empty={procs ? "Measuring…" : "Runs in the Glint app."} />
      </section>
    </div>
  );
}

function MeterCard({ label, value, sub, hist, max, color, fmt, title }: { label: string; value: string; sub: string; hist: number[]; max: number; color: string; fmt: (v: number) => string; title?: string }) {
  return (
    <div className={s.meterCard} title={title}>
      <span className={s.meterLabel}>{label}</span>
      <strong className="tnum">{value}</strong>
      <span className={s.meterSpark}>
        <Sparkline
          values={hist.length > 1 ? hist : [0, 0]}
          width={180}
          height={34}
          max={max}
          color={color}
          tip={(v, i) => <TipText title={i === hist.length - 1 || hist.length < 2 ? "Now" : `${hist.length - 1 - i}s ago`} value={fmt(v)} />}
        />
      </span>
      <span className={`${s.muted} tnum`}>{sub}</span>
    </div>
  );
}

function ProcList({ title, rows, format, total, empty }: { title: string; rows: ProcessRow[]; format: (v: number) => string; total: number; empty: string }) {
  const top = rows.slice(0, 6);
  return (
    <div className={s.procList}>
      <div className={s.sectionHead}>
        <span>{title}</span>
      </div>
      {top.length === 0 ? (
        <p className={s.muted}>{empty}</p>
      ) : (
        <ul>
          {top.map((r) => (
            <li key={r.key} className={s.procRow}>
              <AppImage path={r.path} name={r.name} className={s.procIcon} />
              <span className={s.procName}>{r.name}</span>
              <span className={s.procBar}>
                <span style={{ width: `${total ? Math.min(100, (r.value / total) * 100) : 0}%` }} />
              </span>
              <strong className="tnum">{format(r.value)}</strong>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
