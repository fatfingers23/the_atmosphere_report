import tailwindcss from "@tailwindcss/vite";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";
import {
  OAUTH_CALLBACK_PATH,
  OAUTH_SCOPE,
} from "./src/lib/oauth-config";

const SERVER_HOST = "127.0.0.1";
const SERVER_PORT = 5173;

export default defineConfig({
  server: { host: SERVER_HOST, port: SERVER_PORT },
  plugins: [
    {
      name: "oauth-envs",
      config(_conf, { command }) {
        if (command !== "build") {
          const redirectUri = `http://${SERVER_HOST}:${SERVER_PORT}${OAUTH_CALLBACK_PATH}`;
          process.env.VITE_OAUTH_CLIENT_ID =
            `http://localhost?redirect_uri=${encodeURIComponent(redirectUri)}` +
            `&scope=${encodeURIComponent(OAUTH_SCOPE)}`;
          process.env.VITE_OAUTH_REDIRECT_URI = redirectUri;
        }
      },
    },
    tailwindcss(),
    sveltekit(),
  ],
});
