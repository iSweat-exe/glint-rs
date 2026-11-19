import { Speaker } from "../../components/widget-kit/tiles/icons";
import { SliderCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <SliderCard icon={<Speaker size={13} />} iconRound title="Speakers" value={62} color="var(--sys-blue)" still />;
}
