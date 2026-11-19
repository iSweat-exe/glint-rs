import { SearchConsoleLogo } from "../../components/widget-kit/online/logos";
import { Unavailable } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";

/** Needs Google sign-in (OAuth), which Open Dock doesn't have yet. */
export default function Widget(_: WidgetProps) {
  return <Unavailable logo={<SearchConsoleLogo />} title="Search Console" why="Google sign-in isn't available yet" />;
}
