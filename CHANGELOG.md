# Changelog

## v0.18.1

- `items`, `inventories`, `stash`: 5.0 removed `EntityGraphService.GetInventories`;
  the gateway answers it with `PermissionDenied` "RBAC: access denied". The
  player's inventories now come from `GetInventoriesByHolder` (holder = the
  character geid). No API change.

## v0.18.0

- `telemetry`: the PTU 5.0 schema (exe 2026-11-25, unchanged on 2026-12-18),
  checked against a 38-minute PTU capture (2026-12-18, 44,072 messages).
  Wire-compatible: LIVE 4.10 still decodes, the new fields stay empty.
  - **Breaking:** the passphrase 5.0 requires. `connect(addr, passphrase)`,
    `spawn(addr, passphrase_fn, on_status)` (asked on every connect, so a
    regenerated one is picked up), `passphrase(game_dir)` reads the one the
    game saved in the profile. `Error::TelemetryPassphrase` when missing or
    wrong.
  - `Frame::header` (tick counter, game clock) and `Frame::game` (`GameState`,
    menu open, mode, `Diagnostics`, which is not sent by default).
  - `Vehicle`: `shields`, hull `health`, `master_mode`, `quantum` (state,
    spool, calibration, destination, ETA, distance).
  - `Actor`: `operator_mode`, `location` (place hierarchy with game keys,
    jurisdiction, armistice zone), `tracked_contract`, `crime_stat`,
    `player_name`. The game sends contract details once per revision;
    `TelemetryStream` repeats them in later frames.
  - `actions(addr, passphrase) -> Vec<Action>`: the allowlist of triggerable
    game actions. Lists only; triggering is not offered.
  - `connect` fails with `Error::TelemetryOff` after 5 s when the server is up
    but opens no stream (5.0 without `server.game.telemetry.enabled`). It used
    to hang.
  - **Breaking:** `Instruments::quantum_fuel` is `Option<f32>`.
  - Module docs: switching the stream on in 5.0 (`user.cfg`, passphrase).
- `friends_dump` example requires `backend`; the telemetry-only build compiles
  again.

## v0.17.0

- `friends`: the friend list with presence (`ContactsService.ListContacts`).
  `Dossier::friends() -> Vec<Friend>`: handle, display name (HTML entities
  decoded), account id, player geid, `presence: Option<Presence>` (`None` =
  offline) with `Activity::{Menu, Universe, Other}`. Poll to follow changes;
  the push channel delivers no presence updates.
- `examples/friends_dump.rs`.

## v0.16.0

- **Breaking:** `Dossier::from_launcher(user_agent, env)` and
  `MintOptions::from_credentials(creds, env)` take `auth::Env::{Live, Ptu}`,
  the server environment (and so the account data) to read. The channel
  selected in the launcher is no longer read. Fixes `from_launcher` failing
  with "error decoding response body" while the launcher is on PTU.
  `MintOptions.channel`, `Env::Prod`, `Env::Staging` and
  `Env::from_platform_id` are gone; `Env` is `non_exhaustive`.
- PTU sign-in: `Env::Ptu` mints on channel `PTU`, else `EPTU` (from the
  account's library), signing in to the PTU launcher API from the live
  session (`account/claims` → `signin/claims`, header `X-Rsi-PTU-Token`) as
  the launcher does. `Error::EnvClosed` if no PTU channel is open.
- An environment the account has no character on reports
  `Error::NoCurrentPlayer` (the backend's "Player not found").
- `Error::LauncherHttp { step, status, content_type }`: a launcher step that
  answers an error status with a non-JSON body (an HTML error page) now names
  the step and the status instead of a serde message.

## v0.15.0

- `tokens`: the player's mission token wallet
  (`MissionTokenService.QueryTokens`). `Dossier::mission_tokens() ->
  Vec<MissionToken>`; `TokenKind::{Contract, Tag, Other}` parsed from the
  reason. Completed intros, once-only contracts and chain steps, plus tag
  counters (event points). Not a full contract history.
- `events`: global events (`ScenarioService`), keyed by `MissionScenario`
  GUID. `Dossier::event_status(ids) -> Vec<EventStatus>` (current run only;
  past runs are dropped), `Dossier::event_progress(id) ->
  Option<EventProgress>` (`overall` and `own` points by `Faction` GUID; `None`
  if the event doesn't track progress).
- `examples/tokens_dump.rs`, `examples/events_dump.rs`.

## v0.14.1

- `patchnotes::article` and `commlinks::videos` read RSI's new SPA detail
  pages: the Alexandria URL is `routerParams.props.content.htmlUrl` in
  `data-platform-client-props`; `const s3Url` stays as the fallback for pages
  still served the old way. Fixes "no Alexandria content URL" on 4.10.3 (and
  now 4.10.2), and SPA video comm-links that returned no videos.

## v0.14.0

- Cargo features. `backend` (default) is everything that existed so far;
  `telemetry` is new. `default-features = false, features = ["telemetry"]`
  builds without the launcher store, auth, TLS or HTTP. `Error::Http` exists
  only with `backend`.
- `telemetry`: the game's own local telemetry stream
  (`sc.game.telemetry.v1.GameTelemetryService` on `127.0.0.1:2942`, plaintext;
  the game hosts it with `GRPC_CLIENT_SERVER_ENABLED=true`).
  - `connect(addr) -> TelemetryStream`, `TelemetryStream::next() ->
    Option<Frame>`.
  - `spawn(addr, on_status) -> JoinHandle`: own thread and runtime, reconnects
    every 1–5 s, reports `Status::{Connected, Frame, Idle, Unavailable}`; return
    `ControlFlow::Break` to stop. For callers without an async runtime.
  - `Frame { vehicle, weapons, actor, turret, events }`: a full snapshot per
    message. `Instruments::altitude`, `radar_altitude` and `heading` are `None`
    without a reference body (the game sends `FLT_MAX` and holds the last
    heading). Units are in the docs; `speed` is wrong in quantum travel.
  - `Frame::decode(bytes)`: one raw message, for recorded sessions.
  - `parse_showlocation(text) -> Option<[f64; 3]>`: the `/showlocation`
    clipboard line, system-global metres; anything else is `None`.
- `examples/telemetry_dump.rs`.

## v0.13.1

- `reputation` docs name the sc-holotable lookups (`sc-missions` v0.33.0+)
  that resolve each id: `FactionReputations::by_geid`,
  `ReputationScopes::get`, and `ReputationStandings::get`.

## v0.13.0

- `orgs`: player organizations from the public RSI website, anonymous.
  - `Orgs::citizen_orgs(handle) -> Vec<Membership>`: a citizen's main org
    and affiliations, each with SID, name, logo, member count, the
    citizen's rank title, and stars (0–5).
  - `Orgs::org(sid) -> Org`: name, logo, banner, member count, archetype,
    commitment, role play, primary and secondary focus, and the intro,
    history, manifesto, and charter as text.
  - `Orgs::members(sid, &MemberQuery) -> MemberPage { total, members,
    is_last }`: 32 per page, with optional search. Per `Member`: handle,
    display name, rank, stars, roles, avatar, and whether this is their main
    org.
  - Redacted and hidden entries are kept, with `Visibility` set and no
    personal details.
- `examples/reputations_dump.rs` is now rustfmt-clean.

## v0.12.0

- `Dossier::reputations() -> Vec<Reputation>`: the player's reputation
  standings (`ReputationService.QueryReputations`, player-scoped), one per
  `(org, scope)`. Per `Reputation`: row `id`, `org_geid` (parsed from the
  `entity` urn), `entity`, `scope`, `score`, `scope_id`, `updated_at_ms`, and
  the current `Standing { id, name, min, drift_amount, drift_every_secs,
  gated }`. All ids are DCB keys: `org_geid` = `FactionReputation.GEID`,
  `scope_id` = the `SReputationScopeParams` record with the full rank ladder,
  `Standing::id` = the `SReputationStandingParams` record.
- `examples/reputations_dump.rs`.

## v0.11.0

- `pledge`: the pledge store's ship list from the public RSI website,
  anonymous. `PledgeStore::ships() -> Vec<StoreShip>` walks the store
  GraphQL (30 per page, about 9 calls), newest store page first. Per
  `StoreShip`: ship-matrix `id`, `name`, store `url`, `msrp_cents` (USD),
  `published_at`, and `media` (thumbnail, slideshow, 1920×1080 wallpaper).
  `published_at` is when the store page went up, roughly the first concept
  sale, **not** the in-game release; early rows share a backfill date and a
  few have none.

## v0.10.0

- `auth::library(creds, opts) -> Vec<Game>`: the games and release channels
  this account may play (`games/claims` → `games/library`). Each
  `GameChannel` has id, name, `version` (client changelist), `version_label`,
  `platform_id`, `services_endpoint`, `install_dir`, `weight`, and `network`.
  Account-scoped: a test channel shows only while it is open to this account.
- `Spectrum::hotfix_central() -> Option<HotfixCentral>`: the pinned Hotfix
  Central thread in SC's Patch Notes forum, anonymous, two calls. Includes the
  opening post's last edit time (`edited_ms`), the status block (version,
  date, `hotfix_channel_open`, LIVE client and DGS changelists), the hotfix
  entries newest first (date, headline, builds, channel, items), and the raw
  text.
- `Error::Mint` now also covers `games/library`; its message says "launcher
  step".

## v0.9.0

- `commlinks`: `CommLinks::videos(url) -> Vec<Video { host, id }>`, the
  videos a comm-link embeds (YouTube; Vimeo on a few 2013 posts), with
  `Video::watch_url()`. Reads the comm-link page and its Alexandria fragment;
  the listing carries no video ids. Covers the three page markups seen from
  2013 to now.

## v0.8.0

- `spectrum`: what a staff post answers.
  - `Spectrum::reply(id) -> Reply { id, thread_id, parent_reply_id,
    root_reply_id, member, text, highlight_role_id, is_erased, time_ms }`
    (`/v2/forum/thread/reply/get`); a `None` parent means the reply answers
    the thread opener.
  - `Spectrum::thread_opener(slug) -> ThreadOpener`
    (`/v2/forum/thread/get`).
  - Both work anonymously.
- `Message::mentions: Vec<Mention { member_id, nickname }>` from the chat
  message's `MENTION` entities. Chat has no reply-to relation.
- `lobby_history`'s `before` cursor is documented as inclusive.
- `Member` and `Message` now derive `PartialEq`, `Serialize`, `Deserialize`;
  `Member::is_gm` also reads the v2 forum's `isGm`.

## v0.7.0

- `commlinks`: the comm-link listing from the public RSI website, anonymous.
  `CommLinks::page(&CommLinkQuery)` → `CommLinkPage { items, is_last }`, 10
  per page, filterable by channel, series, kind, and text, newest or oldest
  first. Per `CommLink`: id (from the URL), url, title, kind, channel, text
  summary, thumbnail, comment count, and the relative age as shown plus a
  parsed coarse `Age` — the listing has no absolute dates.

## v0.6.0

- `patchnotes`: LIVE patch notes from the public RSI website, anonymous.
  `PatchNotes::index()` (`/en/patch-notes`, newest first) and
  `PatchNotes::article(url)` → `PatchNoteArticle { releases }`. Per `Release`:
  date, version, channel, patch name, build (`VERSION` line), build info,
  one-line highlights, item counts, and the content as text-only
  `Section`/`Block`s. Covers both article templates (≤ 4.10.1 FAQ, 4.10.2+
  MiniGrid/ArtemisNarrative) and articles that accumulate point releases.
- `Error::Page` for unexpected web-page responses.
- New dependency: `chrono` (no default features, `serde`).
