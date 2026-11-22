import { SAMPLE } from "../../components/widget-kit/home/api";
import type { WidgetProps } from "../types";
import { HomeTiles, SLOTS } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <HomeTiles devices={SAMPLE.slice(0, SLOTS[size])} still />;
}
