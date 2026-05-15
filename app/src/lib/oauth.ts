import { Client } from "@atcute/client";
import type { ActorIdentifier, Did } from "@atcute/lexicons";
import {
  configureOAuth,
  createAuthorizationUrl,
  deleteStoredSession,
  finalizeAuthorization,
  getSession,
  OAuthUserAgent,
  type Session,
} from "@atcute/oauth-browser-client";
import {
  CompositeDidDocumentResolver,
  LocalActorResolver,
  PlcDidDocumentResolver,
  WebDidDocumentResolver,
  XrpcHandleResolver,
} from "@atcute/identity-resolver";

configureOAuth({
  metadata: {
    client_id: import.meta.env.VITE_OAUTH_CLIENT_ID,
    redirect_uri: import.meta.env.VITE_OAUTH_REDIRECT_URI,
  },
  identityResolver: new LocalActorResolver({
    handleResolver: new XrpcHandleResolver({
      serviceUrl: "https://public.api.bsky.app",
    }),
    didDocumentResolver: new CompositeDidDocumentResolver({
      methods: {
        plc: new PlcDidDocumentResolver(),
        web: new WebDidDocumentResolver(),
      },
    }),
  }),
});

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export async function startLogin(handle: string): Promise<void> {
  const authUrl = await createAuthorizationUrl({
    target: { type: "account", identifier: handle as ActorIdentifier },
    scope:
      "atproto rpc?lxm=dad.pds.feed.getNewsPaperSkeleton&aud=* rpc:app.bsky.feed.getFeed?aud=did:web:api.bsky.app#bsky_appview rpc:app.bsky.feed.getFeedSkeleton?aud=did:web:api.bsky.app#bsky_appview",
  });

  // let the browser persist local storage before navigating away
  await sleep(200);
  window.location.assign(authUrl);
}

export async function finalizeLogin(): Promise<{ session: Session }> {
  // server redirects with params in hash, not search string
  const params = new URLSearchParams(location.hash.slice(1));

  // scrub params from URL to prevent replay
  history.replaceState(null, "", location.pathname + location.search);

  const { session } = await finalizeAuthorization(params);
  return { session };
}

export async function resumeSession(
  did: Did,
): Promise<{ session: Session; agent: OAuthUserAgent; rpc: Client }> {
  const session = await getSession(did, { allowStale: true });
  const agent = new OAuthUserAgent(session);
  const rpc = new Client({ handler: agent });
  return { session, agent, rpc };
}

export async function getAppViewRpc(
  did: Did,
): Promise<{ rpc: Client; agent: OAuthUserAgent }> {
  const session = await getSession(did, { allowStale: true });
  const agent = new OAuthUserAgent(session);
  const rpc = new Client({
    handler: agent,
    proxy:
      `${import.meta.env.VITE_APP_VIEW_DID}#newspaper` as `did:web:${string}#${string}`,
  });
  return { rpc, agent };
}

export async function signOut(did: Did): Promise<void> {
  try {
    const session = await getSession(did, { allowStale: true });
    const agent = new OAuthUserAgent(session);
    await agent.signOut();
  } catch {
    deleteStoredSession(did);
  }
}
