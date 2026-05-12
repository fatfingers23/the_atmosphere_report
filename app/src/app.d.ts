// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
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
	}

	interface ImportMeta {
		readonly env: ImportMetaEnv;
	}
}

export {};
