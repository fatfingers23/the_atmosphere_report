// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
import type {} from '$lib/lexicons/index.js';
import type {} from '@atcute/atproto';
import type {} from '@atcute/bluesky';
import type {} from '@atcute/microcosm';

declare global {
	namespace App {
		// interface Error {}
		// interface Locals {}
		// interface PageData {}
		// interface PageState {}
		// interface Platform {}
	}

	interface ImportMetaEnv {
		readonly VITE_OAUTH_CLIENT_ID: string;
		readonly VITE_OAUTH_REDIRECT_URI: string;
		readonly VITE_OAUTH_SCOPE: string;
		readonly VITE_APP_VIEW_DID: string;
	}

	interface ImportMeta {
		readonly env: ImportMetaEnv;
	}
}

export {};
