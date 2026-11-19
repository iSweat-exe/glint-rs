import { OsuRankView } from "../../components/widget-kit/osu/Osu";
import { SAMPLE } from "../../components/widget-kit/osu/model";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  const data = SAMPLE;
  return <OsuRankView size={size} data={data} />;
}
