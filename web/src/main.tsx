import { StrictMode, Suspense, lazy } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import DownloadPage from "./DownloadPage.tsx";

const path = window.location.pathname.replace(/\/+$/, "");
const admin = path === "/admin";
const guide = path.startsWith("/g/");

const AdminApp = lazy(() => import("./AdminApp.tsx"));
const GuidePage = lazy(() => import("./GuidePage.tsx"));

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {admin ? (
      <Suspense fallback={null}><AdminApp /></Suspense>
    ) : guide ? (
      <Suspense fallback={null}><GuidePage /></Suspense>
    ) : (
      <DownloadPage />
    )}
  </StrictMode>
);
