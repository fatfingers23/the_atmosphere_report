import { requireAuth } from "$lib/auth-guard";

export const load = () => requireAuth();
