import type { Did } from "@atcute/lexicons";

const KEY = "atproto:activeDid";

export const auth = $state<{ did: Did | null }>({ did: null });

export function loadFromStorage(): void {
  if (typeof localStorage === "undefined") return;
  const stored = localStorage.getItem(KEY);
  auth.did = stored ? (stored as Did) : null;
}

export function setActiveDid(did: Did | null): void {
  auth.did = did;
  if (typeof localStorage === "undefined") return;
  if (did) {
    localStorage.setItem(KEY, did);
  } else {
    localStorage.removeItem(KEY);
  }
}
