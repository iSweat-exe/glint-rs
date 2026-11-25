import { Component, memo, useEffect, useMemo, type ErrorInfo, type ReactNode } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { getWidget } from "../../widgets/registry";
import { resolveSettings, sharedKey, type SizeKey } from "../../widgets/types";
import s from "./WidgetHost.module.css";
import { describe, log } from "../../lib/log";
import { fmt, messages } from "../../i18n";
import { widgetName } from "../../widgets/i18n";

interface BoundaryProps {
  name: string;
  resetKey: string;
  children: ReactNode;
}

interface BoundaryState {
  error: Error | null;
  key: string;
}

/** One boundary per widget instance: a crash shows a quiet card, never breaks the bar. */
export class WidgetErrorBoundary extends Component<BoundaryProps, BoundaryState> {
  state: BoundaryState = { error: null, key: this.props.resetKey };

  static getDerivedStateFromError(error: Error): Partial<BoundaryState> {
    return { error };
  }

  static getDerivedStateFromProps(props: BoundaryProps, state: BoundaryState): Partial<BoundaryState> | null {
    // Changing size/settings gives the widget another chance.
    return props.resetKey !== state.key ? { error: null, key: props.resetKey } : null;
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    const stack = info.componentStack?.split("\n").slice(0, 6).join("\n") ?? "";
    log.error(`widget ${this.props.name} crashed`, `${describe(error)}\n${stack}`);
  }

  render() {
    if (this.state.error) {
      return (
        <div className={`surface ${s.error}`} title={`${this.props.name}: ${this.state.error.message}`}>
          <span className={s.errorGlyph}>!</span>
          <span className={s.errorName}>{this.props.name}</span>
        </div>
      );
    }
    return this.props.children;
  }
}

interface HostProps {
  instanceId: string;
  widgetId: string;
  size: SizeKey;
  variant?: string;
  settings: Record<string, unknown>;
  /** Gallery previews render the static Preview and never poll. */
  preview?: boolean;
}

export const WidgetHost = memo(function WidgetHost({ instanceId, widgetId, size, variant, settings, preview }: HostProps) {
  const reg = getWidget(widgetId);
  const paused = useUi((u) => u.dockHidden);
  const runtime = useMemo(
    () => ({ active: !preview && !paused, refreshInterval: reg?.manifest.refreshInterval }),
    [preview, paused, reg],
  );
  const shared = useLayout((l) => l.settings.shared);
  const resolved = useMemo(() => (reg ? resolveSettings(reg.manifest, settings, shared) : settings), [reg, settings, shared]);

  // A widget set up before account details were shared: its values become
  // the service's, so the other widgets of the service pick them up.
  useEffect(() => {
    if (!reg || preview) return;
    const current = useLayout.getState().settings.shared ?? {};
    const patch: Record<string, unknown> = {};
    for (const f of reg.manifest.settingsSchema ?? []) {
      const name = sharedKey(f);
      const v = settings[f.key];
      if (name && current[name] === undefined && v !== undefined && v !== f.default) patch[name] = v;
    }
    if (Object.keys(patch).length) useLayout.getState().setSettings({ shared: { ...current, ...patch } });
  }, [reg, settings, preview]);

  if (!reg?.implemented || !reg.Widget || !reg.Preview) {
    return (
      <div className={`surface ${s.error}`} title={fmt(messages().dock.unknownWidget, { id: widgetId })}>
        <span className={s.errorGlyph}>?</span>
      </div>
    );
  }
  const View = preview ? reg.Preview : reg.Widget;
  return (
    <WidgetRuntimeContext.Provider value={runtime}>
      <WidgetErrorBoundary name={widgetName(reg.manifest.id)} resetKey={`${size}|${JSON.stringify(settings)}`}>
        <View instanceId={instanceId} size={size} variant={variant} settings={resolved} />
      </WidgetErrorBoundary>
    </WidgetRuntimeContext.Provider>
  );
});
