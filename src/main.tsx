import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles.css";

// Under Tauri's overlay title bar the toolbar's left edge belongs to macOS's traffic lights.
document.documentElement.dataset.host = "__TAURI_INTERNALS__" in window ? "tauri" : "browser";

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
