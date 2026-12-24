import { QuickPanel } from './QuickPanel';
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles.css";

const quick = new URLSearchParams(location.search).has("quick");
if (quick) document.documentElement.classList.add("quick");

const root = document.getElementById("root");
if (!root) throw new Error("Missing #root element");

createRoot(root).render(
  <StrictMode>
    {quick ? <QuickPanel /> : <App />}
  </StrictMode>
);
