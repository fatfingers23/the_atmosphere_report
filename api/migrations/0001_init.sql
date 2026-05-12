CREATE TABLE logged_in_users (
    did        TEXT PRIMARY KEY,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    rev        TEXT NOT NULL
) STRICT;

CREATE TABLE relationships (
    user    TEXT NOT NULL,
    follows TEXT NOT NULL,
    PRIMARY KEY (user, follows),
    FOREIGN KEY (user) REFERENCES logged_in_users(did) ON DELETE CASCADE
) STRICT;

CREATE INDEX idx_relationships_user    ON relationships(user);
CREATE INDEX idx_relationships_follows ON relationships(follows);

CREATE TABLE feed (
    at_uri     TEXT PRIMARY KEY,
    did        TEXT NOT NULL,
    indexed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX idx_feed_did        ON feed(did);
CREATE INDEX idx_feed_indexed_at ON feed(indexed_at);
