import { MailLogo } from "../../components/widget-kit/online/logos";
import { Unavailable } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";

/** Needs Google sign-in (OAuth), which Open Dock doesn't have yet. */
export default function Widget(_: WidgetProps) {
  return <Unavailable logo={<MailLogo />} title="Gmail" why="Google sign-in isn't available yet" />;
}
