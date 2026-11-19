import { Component, memo, useMemo, type ErrorInfo, type ReactNode } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { useUi } from "../../store/ui";
import { getWidget } from "../../widgets/registry";
import { resolveSettings, type SizeKey } from "../../widgets/types";
import s from "./WidgetHost.module.css";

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
    console.error(`[widget ${this.props.name}]`, error, info.componentStack);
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
  const resolved = useMemo(() => (reg ? resolveSettings(reg.manifest, settings) : settings), [reg, settings]);

  if (!reg?.implemented || !reg.Widget || !reg.Preview) {
    return (
      <div className={`surface ${s.error}`} title={`Unknown widget "${widgetId}"`}>
        <span className={s.errorGlyph}>?</span>
      </div>
    );
  }
  const View = preview ? reg.Preview : reg.Widget;
  return (
    <WidgetRuntimeContext.Provider value={runtime}>
      <WidgetErrorBoundary name={reg.manifest.name} resetKey={`${size}|${JSON.stringify(settings)}`}>
        <View instanceId={instanceId} size={size} variant={variant} settings={resolved} />
      </WidgetErrorBoundary>
    </WidgetRuntimeContext.Provider>
  );
});
