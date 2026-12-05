// Which screen is showing, kept in the URL hash so a refresh comes back to it.
import { useEffect, useState } from "react";
import type { GameId } from "./api/generated/GameId";

export type Route =
  | { screen: "cases" }
  | { screen: "briefing"; gameId: GameId }
  | { screen: "game"; gameId: GameId }
  | { screen: "debrief"; gameId: GameId };

/** An unknown hash is the case list. */
export function parseRoute(hash: string): Route {
  const match = /^#\/games\/([^/]+)(?:\/(briefing|debrief))?$/.exec(hash);
  if (match === null) return { screen: "cases" };
  const gameId = match[1]!;
  return { screen: match[2] === undefined ? "game" : (match[2] as "briefing" | "debrief"), gameId };
}

export function routeHash(route: Route): string {
  switch (route.screen) {
    case "cases":
      return "#/";
    case "briefing":
      return `#/games/${route.gameId}/briefing`;
    case "game":
      return `#/games/${route.gameId}`;
    case "debrief":
      return `#/games/${route.gameId}/debrief`;
  }
}

/** The current route, and a way to go to another one. */
export function useRoute(): [Route, (route: Route) => void] {
  const [route, setRoute] = useState(() => parseRoute(location.hash));
  useEffect(() => {
    const onChange = () => setRoute(parseRoute(location.hash));
    addEventListener("hashchange", onChange);
    return () => removeEventListener("hashchange", onChange);
  }, []);
  return [route, (next) => (location.hash = routeHash(next))];
}
