import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { reportDevPlugin } from "./reportDevPlugin.ts";

export default defineConfig({
  plugins: [react(), tailwindcss(), reportDevPlugin()],
  server: {
    port: 5173,
    fs: { allow: [".."] }
  }
});
