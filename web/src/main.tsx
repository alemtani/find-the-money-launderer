import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
// The theme's typeface, bundled with the app rather than fetched from a font service.
import "@fontsource/jetbrains-mono/latin-400.css";
import "@fontsource/jetbrains-mono/latin-500.css";
import "@fontsource/jetbrains-mono/latin-700.css";
import "./app.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
