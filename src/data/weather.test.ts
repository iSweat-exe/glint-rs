import { describe, expect, it } from "vitest";
import { conditionFromCode, conditionLabel, fromOpenMeteo } from "./weather";

describe("WMO codes", () => {
  it("maps codes to conditions", () => {
    expect(conditionFromCode(0)).toBe("clear");
    expect(conditionFromCode(2)).toBe("partly-cloudy");
    expect(conditionFromCode(45)).toBe("fog");
    expect(conditionFromCode(53)).toBe("drizzle");
    expect(conditionFromCode(61)).toBe("rain");
    expect(conditionFromCode(65)).toBe("heavy-rain");
    expect(conditionFromCode(81)).toBe("rain");
    expect(conditionFromCode(73)).toBe("snow");
    expect(conditionFromCode(95)).toBe("storm");
  });

  it("labels day and night differently for clear skies", () => {
    expect(conditionLabel("clear", true)).toBe("Sunny");
    expect(conditionLabel("clear", false)).toBe("Clear");
  });
});

describe("fromOpenMeteo", () => {
  const hours = Array.from({ length: 48 }, (_, i) => `2026-11-18T${String(i % 24).padStart(2, "0")}:00`).map((t, i) =>
    i >= 24 ? t.replace("11-18", "11-19") : t,
  );
  const response = {
    current: {
      time: "2026-11-18T17:00",
      temperature_2m: 14.4,
      apparent_temperature: 12.9,
      relative_humidity_2m: 71,
      wind_speed_10m: 9.8,
      weather_code: 2,
      is_day: 0,
    },
    hourly: {
      time: hours,
      temperature_2m: hours.map((_, i) => i),
      weather_code: hours.map(() => 61),
      is_day: hours.map(() => 0),
      precipitation_probability: hours.map(() => 40),
    },
    daily: {
      time: ["2026-11-18", "2026-11-19"],
      weather_code: [2, 3],
      temperature_2m_max: [16, 13],
      temperature_2m_min: [9, 8],
      sunrise: ["2026-11-18T08:04", "2026-11-19T08:05"],
      sunset: ["2026-11-18T17:06", "2026-11-19T17:05"],
      uv_index_max: [1.2, 0.9],
      precipitation_probability_max: [20, 60],
    },
  };

  it("maps current conditions, today's range and sun times", () => {
    const w = fromOpenMeteo(response, "Paris");
    expect(w).toMatchObject({
      location: "Paris",
      temperature: 14.4,
      apparent: 12.9,
      humidity: 71,
      condition: "partly-cloudy",
      isDay: false,
      high: 16,
      low: 9,
      now: "17:00",
      sunrise: "08:04",
      sunset: "17:06",
    });
    expect(w.daily).toHaveLength(2);
    expect(w.daily[1]).toMatchObject({ condition: "cloudy", high: 13, pop: 60 });
  });

  it("starts the hourly forecast at the current hour", () => {
    const w = fromOpenMeteo(response, "Paris");
    expect(w.hourly[0]).toMatchObject({ time: "17:00", temp: 17, condition: "rain", pop: 40 });
    expect(w.hourly).toHaveLength(24);
  });
});
