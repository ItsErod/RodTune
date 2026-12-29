import { StrictMode, Suspense, lazy } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App.tsx";
import { watchFirstSecond } from "./smoothMode";

const path = window.location.pathname.replace(/\/+$/, "");
const admin = path === "/admin";
const guide = path.startsWith("/g/");

watchFirstSecond();

const AdminApp = lazy(() => import("./AdminApp.tsx"));
const GuidePage = lazy(() => import("./GuidePage.tsx"));

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {admin ? (
      <Suspense fallback={null}><AdminApp /></Suspense>
    ) : guide ? (
      <Suspense fallback={null}><GuidePage /></Suspense>
    ) : (
      <App />
    )}
  </StrictMode>
);
