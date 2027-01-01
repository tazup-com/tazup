// Assemble dist/: compiled JS (from tsc) + static assets.
// Output is plain static files — deployable to Azure Static Web Apps,
// any static host, or eventually Tazup nodes themselves.
import { copyFileSync, mkdirSync } from "node:fs";

mkdirSync("dist", { recursive: true });
copyFileSync("index.html", "dist/index.html");
copyFileSync("styles.css", "dist/styles.css");
console.log("dist/ ready: index.html, styles.css, main.js");
