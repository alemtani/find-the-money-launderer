import { CaseList } from "./screens/CaseList";
import { DebriefScreen } from "./screens/DebriefScreen";
import { GameScreen } from "./screens/GameScreen";
import { Help } from "./screens/Help";
import { Dialog, OverlayProvider, useOverlay } from "./overlay";
import { useRoute } from "./route";

/** The app's name across the top of every screen, then the screen the route names, with help over
 * it when open. */
export function App() {
  return (
    <OverlayProvider>
      <header className="app-bar">Clean Money Moves</header>
      <Screen />
      <HelpDialog />
    </OverlayProvider>
  );
}

function HelpDialog() {
  const { overlay, close } = useOverlay();
  return (
    <Dialog open={overlay === "help"} label="Help" onClose={close}>
      <Help onClose={close} />
    </Dialog>
  );
}

function Screen() {
  const { route, notice, go } = useRoute();
  switch (route.screen) {
    case "cases":
      return <CaseList onOpen={go} notice={notice} />;
    case "game":
      return (
        <GameScreen key={route.gameId} gameId={route.gameId} client={route.client} onOpen={go} />
      );
    case "debrief":
      return <DebriefScreen key={route.gameId} gameId={route.gameId} onOpen={go} />;
  }
}
