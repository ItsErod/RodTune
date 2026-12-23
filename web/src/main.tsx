import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App.tsx";
import AdminApp from "./AdminApp.tsx";
import GuidePage from "./GuidePage.tsx";

const path = window.location.pathname.replace(/\/+$/, "");
const admin = path === "/admin";
const guide = path.startsWith("/g/");

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {admin ? <AdminApp /> : guide ? <GuidePage /> : <App />}
  </StrictMode>
);
