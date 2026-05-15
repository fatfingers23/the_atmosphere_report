import tailwindcss from "@tailwindcss/vite";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";
import metadata from "./static/oauth-client-metadata.json" with { type: "json" };

const SERVER_HOST = "127.0.0.1";
const SERVER_PORT = 5173;

export default defineConfig({
  server: { host: SERVER_HOST, port: SERVER_PORT },
  plugins: [
    {
      name: "oauth-envs",
      config(_conf, { command }) {
        if (command === "build") {
          process.env.VITE_OAUTH_CLIENT_ID = metadata.client_id;
          process.env.VITE_OAUTH_REDIRECT_URI = metadata.redirect_uris[0];
        } else {
          const redirectUri = `http://${SERVER_HOST}:${SERVER_PORT}${new URL(metadata.redirect_uris[0]).pathname}`;
          process.env.VITE_OAUTH_CLIENT_ID =
            `http://localhost?redirect_uri=${encodeURIComponent(redirectUri)}` +
            `&scope=${encodeURIComponent(metadata.scope)}`;
          process.env.VITE_OAUTH_REDIRECT_URI = redirectUri;
        }
      },
    },
    tailwindcss(),
    sveltekit(),
  ],
});
