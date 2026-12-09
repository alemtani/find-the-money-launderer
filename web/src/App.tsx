import { Briefing } from "./screens/Briefing";
import { CaseList } from "./screens/CaseList";
import { DebriefScreen } from "./screens/DebriefScreen";
import { GameScreen } from "./screens/GameScreen";
import { Help } from "./screens/Help";
import { useRoute } from "./route";

/** The app's name across the top of every screen, then the screen the route names. */
export function App() {
  return (
    <>
      <header className="app-bar">Clean Money Moves</header>
      <Screen />
    </>
  );
}

function Screen() {
  const { route, notice, go } = useRoute();
  switch (route.screen) {
    case "cases":
      return <CaseList onOpen={go} notice={notice} />;
    case "help":
      return <Help />;
    case "briefing":
      return <Briefing key={route.gameId} gameId={route.gameId} onOpen={go} />;
    case "game":
      return (
        <GameScreen key={route.gameId} gameId={route.gameId} client={route.client} onOpen={go} />
      );
    case "debrief":
      return <DebriefScreen key={route.gameId} gameId={route.gameId} onOpen={go} />;
  }
}
