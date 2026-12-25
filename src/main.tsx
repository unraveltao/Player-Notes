import { QuickPanel } from './QuickPanel';
import { Orb } from "./Orb";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";

document.documentElement.classList.add("quick");

const root = document.getElementById("root");
if (!root) throw new Error("Missing #root element");

createRoot(root).render(
  <StrictMode>
    {new URLSearchParams(location.search).has("orb") ? <Orb /> : <QuickPanel />}
  </StrictMode>
);
