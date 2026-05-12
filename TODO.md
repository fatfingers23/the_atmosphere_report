- Bring in the svelte project
- Set it up
- try the getFeedSkelton
- Make a cache wrapper for fjall
- Bring in sqlx


# How Feeds work
- https://selfhosted.social/xrpc/app.bsky.feed.getFeed?feed=at%3A%2F%2Fdid%3Aplc%3A3guzzweuqraryl3rdkimjamk%2Fapp.bsky.feed.generator%2Ffor-you&cursor=tMX2oQeGpgLc1gGIqAPkUszdAdgSgrwD9EFmroABjkeGPfB2%2FBD2rAHYHej7AY6RAcwB1DfgC8a3AsYo%2FPIBtkioLJSzAdJIqjE%3D_21600&limit=30


- getPref to get feeds (can hard code for now)
- getFeedGenerator to get details about the feed


//What the end feed looks like 
https://api.graze.social/xrpc/app.bsky.feed.getFeedSkeleton?feed=at://did:plc:rnpkyqnmsw4ipey6eotbdnnf/app.bsky.feed.generator/Cornbread


# What happens when someone logs in
- When the user logs in for the first time we pull their repo and get everyone they follow
- Should probably show a "loading" spinner while we fetch the feed
- When we see a record go by that the user follows we add it to the sqlx database
- when the user loads the feed we load in 2 feeds, a bsky one they select and one from our system which is mixed
