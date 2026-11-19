import { defineWidget } from "../types";
import { manifest } from "./manifest";
import Preview from "./preview";
import Widget from "./Widget";

export default defineWidget({ manifest, Widget, Preview });
