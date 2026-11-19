import type { WidgetProps } from "../types";
import { StorageView } from "./view";

export default function StoragePreview(_: WidgetProps) {
  return <StorageView free={24e9} total={476e9} />;
}
