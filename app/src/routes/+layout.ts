import { loadFromStorage } from "$lib/auth.svelte";

export const ssr = false;
export const prerender = false;
export const load = () => {
  loadFromStorage();
};
