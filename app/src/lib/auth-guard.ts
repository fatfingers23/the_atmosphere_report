import { redirect } from "@sveltejs/kit";
import { auth, loadFromStorage } from "$lib/auth.svelte";

export function requireAuth() {
  loadFromStorage();
  if (!auth.did) {
    redirect(302, "/login");
  }
  return { did: auth.did };
}
