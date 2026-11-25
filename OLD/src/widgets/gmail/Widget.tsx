import { MailLogo } from "../../components/widget-kit/online/logos";
import { Unavailable } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

/** Needs Google sign-in (OAuth), which Glint doesn't have yet. */
export default function Widget(_: WidgetProps) {
  return <Unavailable logo={<MailLogo />} title="Gmail" why={messages().widgets.googleUnavailable} />;
}
