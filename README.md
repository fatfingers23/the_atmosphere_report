# The Atmosphere Report

This project explores what would a timeline of different lexicons look like?  A personal news paper showing you updates happening on The Atmosphere. This was my project for the atproto episode of [CodeTV](https://www.youtube.com/@codetv-dev). You can try it out a [news.modelo.social](https://news.modelo.social), but just know right now it's mostly a demo and more than likely has a couple of bugs.


> If you want to see the original code of this project as the day of the CodeTV recording check this commit {placeholder}, and [this]() was the one that added no new features but did some work so it could be deployed easily. Everything after is new features.

![A picture of the timeline](.tangled/images/timeline.png)

# How does it work?

When you login for the first time the backend saves a list of who you follow. Then watches the [firehose](https://atproto.com/guides/streaming-data#firehose) of the atprotocol for those users you follow. If it sees that any of your following listen to a song recorded on [teal.fm](https://teal.fm), like a package on [npmx.dev](https://npmx.dev), or stars a repo on [tangled.org](https://tangled.org), it saves the [at-uri](https://atproto.com/specs/at-uri-scheme) of that record to the database. Then when you load the feed it shows a timeline combined of those with Bluesky posts from the wonderful [For You feed](https://foryou.club/). The backend just serves an array of the at-uris, with the client loading the content of those records [slingshot](https://slingshot.microcosm.blue/#description/introduction) from [microcosm](https://www.microcosm.blue/)


# Notes
- [app](./app) Is a Svelte frontend with [oauth](https://atproto.com/guides/auth#what-is-o-auth) that uses [@atcute](https://tangled.org/mary.my.id/atcute) packages for interacting with the atprotocol, including making authenticated [XRPC requests](https://atproto.com/specs/xrpc) to the [api](./api) backend.
- [api](./api) Is an axum backend that serves the XRPC endpoint found in [./lexicons/dad/pds/feed/getNewsPaperSkeleton.json](./lexicons/dad/pds/feed/getNewsPaperSkeleton.json) as well as the firehose listener. The API uses the [jacquard crates](https://crates.io/crates/jacquard) to interact with the atprotocol.

# Will you finish this project?
Good question. no idea. I'd like to keep playing around with it, add the ability to select the Bsky feed, filter which records to see, make actual cards for the other lexicons, as well as add other lexicons. But no idea if I will be able to find the time. But, good chance you will see these ideas in other atproto applications I work on.
