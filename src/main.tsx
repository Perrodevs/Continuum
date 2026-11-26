import { createRoot } from "react-dom/client";
import App from "./App";
import { StorageBoundary } from "./IntegrityPanels";
import "highlight.js/styles/github-dark.css";
import "./style.css";

createRoot(document.getElementById("root")!).render(<StorageBoundary><App /></StorageBoundary>);
