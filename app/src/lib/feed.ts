import { Client, simpleFetchHandler } from "@atcute/client";
import type { AppBskyFeedDefs } from "@atcute/bluesky";
import type { ActorIdentifier, Did, ResourceUri } from "@atcute/lexicons";
import { parseCanonicalResourceUri } from "@atcute/lexicons/syntax";
import { getAppViewRpc } from "./oauth";
import { getSession, OAuthUserAgent } from "@atcute/oauth-browser-client";

//Hard coded to the amazing for-you feed
export const BLUESKY_FEED_URI =
  "at://did:plc:3guzzweuqraryl3rdkimjamk/app.bsky.feed.generator/for-you";

const SLINGSHOT_SERVICE = "https://slingshot.microcosm.blue";

const slingshot = new Client({
  handler: simpleFetchHandler({ service: SLINGSHOT_SERVICE }),
});

export type BskyPostView = AppBskyFeedDefs.PostView;

export type FeedEntry =
  | { kind: "bsky"; key: string; post: BskyPostView }
  | {
      kind: "tangled-star";
      key: string;
      uri: string;
      repo: Did;
      record: unknown;
    }
  | { kind: "teal-play"; key: string; uri: string; repo: Did; record: unknown }
  | {
      kind: "teal-play-group";
      key: string;
      repo: Did;
      entries: { uri: string; record: unknown }[];
    }
  | { kind: "npmx-like"; key: string; uri: string; repo: Did; record: unknown }
  | {
      kind: "unknown";
      key: string;
      uri: string;
      nsid: string;
      repo: Did;
      record: unknown;
    };

export async function loadBlueskyFeed(did: Did): Promise<FeedEntry[]> {
  const feedCursor = `"feed:cursor"`;
  const storedCursor = localStorage.getItem(feedCursor);

  const session = await getSession(did, { allowStale: true });
  const agent = new OAuthUserAgent(session);
  const rpc = new Client({
    handler: agent,
  });
  const response = await rpc.get("app.bsky.feed.getFeed", {
    params: {
      feed: BLUESKY_FEED_URI as ResourceUri,
      limit: 25,
      cursor: storedCursor ?? undefined,
    },
  });
  if (!response.ok) {
    const msg = response.data.message ?? response.data.error;
    throw new Error(`getFeed failed: ${msg}`);
  }

  if (response.data.cursor) {
    localStorage.setItem(feedCursor, response.data.cursor);
  }

  return response.data.feed.map((item) => ({
    kind: "bsky",
    key: item.post.uri,
    post: item.post,
  }));
}

export async function loadNewspaperSkeleton(did: Did): Promise<FeedEntry[]> {
  const { rpc } = await getAppViewRpc(did);
  const response = await rpc.get("dad.pds.feed.getNewsPaperSkeleton", {
    params: { feed: did as unknown as ActorIdentifier, limit: 25 },
  });
  if (!response.ok) {
    const msg = response.data.message ?? response.data.error;
    throw new Error(`getNewsPaperSkeleton failed: ${msg}`);
  }
  const hydrated = await Promise.allSettled(
    response.data.feed.map((item) =>
      hydrateItem(item.post, item.additionalUris ?? []),
    ),
  );
  const out: FeedEntry[] = [];
  for (const r of hydrated) {
    if (r.status === "fulfilled" && r.value) {
      out.push(r.value);
    } else if (r.status === "rejected") {
      console.warn("hydrateItem rejected:", r.reason);
    }
  }
  return out;
}

async function fetchRecord(
  uri: string,
): Promise<{ repo: Did; collection: string; record: unknown } | null> {
  let parsed: { repo: Did; collection: string; rkey: string };
  try {
    const p = parseCanonicalResourceUri(uri as ResourceUri);
    parsed = { repo: p.repo, collection: p.collection, rkey: p.rkey };
  } catch (e) {
    console.warn("failed to parse at-uri", uri, e);
    return null;
  }

  const res = await slingshot.get("com.atproto.repo.getRecord", {
    params: {
      repo: parsed.repo,
      collection: parsed.collection as `${string}.${string}.${string}`,
      rkey: parsed.rkey,
    },
  });
  if (!res.ok) {
    console.warn("slingshot getRecord failed", uri, res.data);
    return null;
  }
  return {
    repo: parsed.repo,
    collection: parsed.collection,
    record: res.data.value as unknown,
  };
}

async function hydrateItem(
  uri: string,
  additionalUris: string[],
): Promise<FeedEntry | null> {
  const head = await fetchRecord(uri);
  if (!head) return null;

  if (
    additionalUris.length > 0 &&
    head.collection === "fm.teal.alpha.feed.play"
  ) {
    const tail = await Promise.allSettled(additionalUris.map(fetchRecord));
    const entries: { uri: string; record: unknown }[] = [
      { uri, record: head.record },
    ];
    additionalUris.forEach((extraUri, i) => {
      const r = tail[i];
      if (r.status === "fulfilled" && r.value) {
        entries.push({ uri: extraUri, record: r.value.record });
      }
    });
    return {
      kind: "teal-play-group",
      key: uri,
      repo: head.repo,
      entries,
    };
  }

  const base = { key: uri, uri, repo: head.repo };
  switch (head.collection) {
    case "sh.tangled.feed.star":
      return { ...base, kind: "tangled-star", record: head.record };
    case "fm.teal.alpha.feed.play":
      return { ...base, kind: "teal-play", record: head.record };
    case "dev.npmx.feed.like":
      return { ...base, kind: "npmx-like", record: head.record };
    default:
      return {
        ...base,
        kind: "unknown",
        nsid: head.collection,
        record: head.record,
      };
  }
}

export function interleave<T>(a: T[], b: T[]): T[] {
  const out: T[] = [];
  const max = Math.max(a.length, b.length);
  for (let i = 0; i < max; i++) {
    if (i < a.length) out.push(a[i]);
    if (i < b.length) out.push(b[i]);
  }
  return out;
}
