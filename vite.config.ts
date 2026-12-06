import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "node:path";

// "@clappkit" is the shared front-end half: plain .ts inside the clappkit submodule,
// resolved by this alias, so no npm package and no new dependency is added.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  resolve: {
    alias: {
      "@clappkit": path.resolve(__dirname, "clappkit/web"),
      // The submodule has no node_modules of its own, so its bare imports resolve by
      // walking up into ours — which is what we want, and is why the shared hooks run on
      // the SAME React instance as the app rather than a second copy ("invalid hook
      // call"). These aliases say so outright. Aliases match a whole segment, so
      // `react-dom` is untouched.
      "@tauri-apps/api": path.resolve(__dirname, "node_modules/@tauri-apps/api"),
      react: path.resolve(__dirname, "node_modules/react"),
    },
  },
  server: { port: Number(process.env.PORT) || 1425, strictPort: true, fs: { allow: ["."] } },
  build: { target: "safari15", outDir: "dist-web" },
});
