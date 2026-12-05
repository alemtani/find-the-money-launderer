import { Briefing } from "./screens/Briefing";
import { CaseList } from "./screens/CaseList";
import { DebriefScreen } from "./screens/DebriefScreen";
import { GameScreen } from "./screens/GameScreen";
import { useRoute } from "./route";

export function App() {
  const [route, go] = useRoute();
  switch (route.screen) {
    case "cases":
      return <CaseList onOpen={go} />;
    case "briefing":
      return <Briefing key={route.gameId} gameId={route.gameId} onOpen={go} />;
    case "game":
      return <GameScreen key={route.gameId} gameId={route.gameId} />;
    case "debrief":
      return <DebriefScreen key={route.gameId} gameId={route.gameId} />;
  }
}
