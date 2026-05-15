export type TealPlay = {
  trackName: string | null;
  artist: string | null;
  releaseName: string | null;
  originUrl: string | null;
  playedTime: string | null;
};

type RawPlay = {
  trackName?: string;
  artists?: Array<{ artistName?: string }>;
  releaseName?: string;
  originUrl?: string;
  playedTime?: string;
};

export function parseTealPlay(record: unknown): TealPlay {
  const r = record as RawPlay | null | undefined;
  return {
    trackName: typeof r?.trackName === "string" ? r.trackName : null,
    artist:
      Array.isArray(r?.artists) &&
      typeof r.artists[0]?.artistName === "string"
        ? r.artists[0].artistName
        : null,
    releaseName: typeof r?.releaseName === "string" ? r.releaseName : null,
    originUrl: typeof r?.originUrl === "string" ? r.originUrl : null,
    playedTime: typeof r?.playedTime === "string" ? r.playedTime : null,
  };
}
