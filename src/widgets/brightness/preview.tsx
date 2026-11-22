import { Sun } from "../../components/widget-kit/tiles/icons";
import { SliderCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Preview(_: WidgetProps) {
  return <SliderCard icon={<Sun size={15} filled={false} />} title={messages().widgets.brightness} value={70} color="#f2f2f7" still />;
}
