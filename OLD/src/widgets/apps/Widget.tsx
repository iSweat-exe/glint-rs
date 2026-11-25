import type { WidgetProps } from "../types";
import AppsPreview from "./preview";

/** Never mounted by the dock (it draws `AppsCluster` instead); a static row as a fallback. */
export default function AppsWidget(props: WidgetProps) {
  return <AppsPreview {...props} />;
}
