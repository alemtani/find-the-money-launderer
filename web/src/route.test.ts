import { describe, expect, it } from "vitest";
import { parseRoute, routeHash } from "./route";

describe("parseRoute", () => {
  it("reads the case list, the briefing and the game", () => {
    expect(parseRoute("")).toEqual({ screen: "cases" });
    expect(parseRoute("#/")).toEqual({ screen: "cases" });
    expect(parseRoute("#/games/g_123/briefing")).toEqual({ screen: "briefing", gameId: "g_123" });
    expect(parseRoute("#/games/g_123")).toEqual({ screen: "game", gameId: "g_123" });
    expect(parseRoute("#/games/g_123/debrief")).toEqual({ screen: "debrief", gameId: "g_123" });
  });

  it("sends an unknown hash to the case list", () => {
    expect(parseRoute("#/nowhere")).toEqual({ screen: "cases" });
    expect(parseRoute("#/games/")).toEqual({ screen: "cases" });
    expect(parseRoute("#/games/g_1/feedback")).toEqual({ screen: "cases" });
  });
});

describe("routeHash", () => {
  it("writes each route", () => {
    expect(routeHash({ screen: "cases" })).toBe("#/");
    expect(routeHash({ screen: "briefing", gameId: "g_123" })).toBe("#/games/g_123/briefing");
    expect(routeHash({ screen: "game", gameId: "g_123" })).toBe("#/games/g_123");
    expect(routeHash({ screen: "debrief", gameId: "g_123" })).toBe("#/games/g_123/debrief");
  });

  it("round-trips through parseRoute", () => {
    for (const route of [
      { screen: "cases" },
      { screen: "briefing", gameId: "g_9" },
      { screen: "game", gameId: "g_9" },
      { screen: "debrief", gameId: "g_9" },
    ] as const) {
      expect(parseRoute(routeHash(route))).toEqual(route);
    }
  });
});
