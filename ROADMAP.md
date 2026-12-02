# Roadmap

Step-by-step path from this Zotero checkout to a Rust host that opens the same library and speaks the same protocols. The background is [the rewrite guide](<reports/Zotero Rust rewrite guide.md>). Check a box when that step’s done condition is true on this tree.

**Now:** [S1](#s1), the SQL date predicates.

Three finish lines, in order:

1. **Logic.** Zotero-owned behavior matches: date and query strings, item JSON, `zotero.sqlite` version rows and keys, search id sets, the full-text cache rules, sync headers and status codes, and the localhost API on port 23119.
2. **Process.** One Rust process opens the library, serves that API, syncs, and hosts the JavaScript engines (translators, citeproc-js, the reader, the note editor). The window can still be the current HTML. This is [S39](#s39).
3. **Engines.** Each hosted engine is replaced after its own suite passes. Citations stay on citeproc-js until [`citeTest.js`](test/tests/citeTest.js) and [`bibliographyTest.js`](test/tests/bibliographyTest.js) match. Translator bodies stay in the translators repository. The reader and the note editor stay hosted until annotations and the note HTML match.

Schema headers stay the ones in this tree: userdata `-- 131`, system `-- 32`, triggers `-- 18`, compatibility at most 9. Attachment paths stay `storage/<KEY>/` with an 8-character `[A-Z0-9]` key.

## How a step is done

One step is one behavior and one green check.

1. Extract a module Node can import. [`date.js`](chrome/content/zotero/xpcom/utilities/date.js) is an IIFE that reads `Zotero.locale` and `Zotero.File`, so the first `analyze` target is that extract. `analyze --whole-app` on the Firefox tree is a later question.
2. Edit on a branch of this checkout. Copy the extract to a second checkout before `record`. Recording runs the original. On the machine where this work started, that copy is `~/Projects/zotero-rs-record`.
3. `bridge` with `--end-state bindings` while Firefox JavaScript still calls the function. Confirm that choice on the first bridge.
4. Write `src/port.rs` only. Then `build`, `diff`, and `gate`. Use `--pin-clock` when the function reads the clock or “today”.
5. `bench` before `enable`. Enable inside the Firefox client when the recorded call pattern is at least as fast as the JavaScript, or when the call is a batch (`--batch`).
6. Keep a recorded bug until `gate` passes. Change it with an explicit decision and a `known-diffs.jsonl` line.

```bash
# from the record copy, after the extract is there
rust-anything analyze <extract-folder> --lang ts
rust-anything bridge . <unit-id> --end-state bindings
rust-anything record rust/<unit>-rs --pin-clock
# write rust/<unit>-rs/src/port.rs
rust-anything build rust/<unit>-rs
rust-anything diff rust/<unit>-rs
rust-anything gate rust/<unit>-rs
```

`gate` is the done check for a pure unit: recorded cases match (error class compared, message text left for a hand check), plus fmt, clippy with warnings denied, tests, and the cheat checks. Held-out inputs apply to TypeScript and JavaScript napi ports. Later phases use the Mocha files named on each step. Those still run with `test/runtests.sh` inside a built client.

Build fixtures for database work. Leave personal libraries and `api.zotero.org` out of recording.

## Phase A. Pure functions

Same return values for the same inputs. Locale and [`dateFormats.json`](resource/schema/dateFormats.json) / [`schema.json`](resource/schema/global/schema.json) are fixtures passed in. SQL text and sqlite bytes wait for later phases.

- [ ] <a id="s1"></a>**S1.** Extract SQL date predicates from [`date.js`](chrome/content/zotero/xpcom/utilities/date.js): `isSQLDate`, `isSQLDateTime`, `isSQLDateTimeWithoutSeconds`, `sqlHasYear`, `sqlHasMonth`, `sqlHasDay`. Done when `gate` passes on strings, with no `Zotero.*` globals.
- [ ] **S2.** `sqlToDate`, `dateToSQL`, `dateToISO`, `isoToDate`, `isoToSQL`, `sqlToISO8601`, `isISODate`. Done when `gate` passes with `--pin-clock`.
- [ ] **S3.** `isHTTPDate`. Done when `gate` passes.
- [ ] **S4.** `init`, `getMonths`, `getLocaleDateOrder`, with `dateFormats.json` passed in. Locales from [`dateTest.js`](test/tests/dateTest.js): `en-US`, `fr-FR`, `fr`, `fr-ZZ`, unknown `zz`. Done when `gate` passes and a missing JSON throws, as `init` does today.
- [ ] **S5.** `strToDate`, `strToISO`, `strToMultipart`, `isMultipart`, `multipartToSQL`, `multipartToStr`, `parseDescriptiveString`. Done when `gate` passes with the locale pinned.
- [ ] **S6.** `looksLikeEDTF`, `parseEDTF`, `parseEraYear`. Done when `gate` passes.
- [ ] **S7.** `formatDate`, `toRelativeDate`, `toFriendlyDate`, `getFileDateString`, `getFileTimeString`. Done when `gate` passes with the clock and locale pinned.
- [ ] **S8.** From [`searchQuery.js`](chrome/content/zotero/xpcom/searchQuery.js): `tokenize`, `parse`, `formatValue`, `hasOpenQuote`. Done when `gate` passes. `getSearch` and `addToSearch` wait until a library opens. Oracle: the parse and tokenize blocks of [`searchQueryTest.js`](test/tests/searchQueryTest.js).
- [ ] **S9.** From [`uri.js`](chrome/content/zotero/xpcom/uri.js): the path regex, `toAPIURL`, `toWebURL`. Done when `gate` passes on URI strings. `getURIItemLibraryKeyFromDB` and builders that read live library state wait. Split those cases out of [`uriTest.js`](test/tests/uriTest.js).
- [ ] **S10.** Lookups in [`itemFields.js`](chrome/content/zotero/xpcom/data/itemFields.js) (`getName`, `getID`, `isValidForType`, the base-field maps, `isDate`, and the other table reads) fed by a snapshot of `schema.json`. Done when `gate` passes with no database `init()`. Oracle: [`itemFieldsTest.js`](test/tests/itemFieldsTest.js).
- [ ] **S11.** [`getFileBaseNameFromItem`](chrome/content/zotero/xpcom/attachments.js) and `normalizeRenameTemplate`, with the item as plain JSON. The default template is in [`renameFiles.mjs`](chrome/content/zotero/renameFiles.mjs). Done when `gate` passes on basenames. `renameFilesFromParent` loads the library and stays where it is.
- [ ] **S12.** From [`duplicates.js`](chrome/content/zotero/xpcom/duplicates.js): `DisjointSetForest`, `normalizeString`, and `processRows` on row arrays already fetched. Done when `gate` passes. The SQL and `tmpDuplicates_*` wait for Phase C.
- [ ] **S13.** `Item.toJSON` / `fromJSON` on a fixture object (key, version, itemType, fields, creators, attachment link mode). Done when `gate` passes on the Web API object shape.
- [ ] **S14.** `Utilities.Item.itemToCSLJSON` and `extraToCSL`. Done when `gate` passes. citeproc-js stays embedded.
- [ ] **S15.** `bench` each gated crate. Enable a unit in the Firefox client when its call pattern is at least as fast as the JavaScript, or when the call is a batch. Done when each unit has a one-line note (enabled, or left in JS until a batch boundary) and [`dateTest.js`](test/tests/dateTest.js) still passes for every unit that was enabled.

Finish S1 before bridging S2.

## Phase B. Open an existing library

A copy of a current `zotero.sqlite` opens. Version rows match [`schema.js`](chrome/content/zotero/xpcom/schema.js). Userdata older than 76 is rejected. Compatibility above 9 is rejected. A database newer than the bundled SQL is rejected. Keys, fields, and creators round-trip. Files resolve under `storage/<KEY>/`. WAL is on when the filesystem allows it and checkpointed on close. Foreign keys stay on outside migrations. The sqlite bytes may differ. Use fixtures.

- [ ] **S16.** Open an empty file the way [`db.js`](chrome/content/zotero/xpcom/db.js) does: WAL when possible, `synchronous=NORMAL`, `foreign_keys=ON`, an 8 MB cache, and the same exclusive-locking branch as the client. Close runs `wal_checkpoint(TRUNCATE)`. Done when a test opens, sets those pragmas, closes, and leaves no leftover `-wal`.
- [ ] **S17.** Read the `version` table and apply the refusals above. Parse SQL headers the way `schema.js` does (`/^-- ([0-9]+)/`) from [`userdata.sql`](resource/schema/userdata.sql), [`system.sql`](resource/schema/system.sql), and [`triggers.sql`](resource/schema/triggers.sql). Done when tests cover too-old userdata, too-new compatibility, and newer-than-bundled.
- [ ] **S18.** Load `system.sql`. Existing system ids stay. Global item types come from `schema.json`. Done when a wipe-and-reload of the system tables keeps ids.
- [ ] **S19.** Port a single step of `_migrateUserDataSchema` (one real step of the loop) on a fixture at that version. Back up before the upgrade, as the client does. Done when the version row moves by one and the integrity check passes.
- [ ] **S20.** Walk the loop from the fixture’s version up to 131, one integer at a time, foreign keys off inside the transaction and on after. Set `legacy_alter_table` when `fromVersion <= 113`. Done when the final version rows are 131 / 32 / 18.
- [ ] **S21.** Insert and read one item. The key matches `^[A-Z0-9]{8}$`. Fields and creators round-trip. The attachment directory is `storage/<KEY>/` with the library id absent from the path. Done when that round-trip test passes.
- [ ] **S22.** Compare version rows and a sample of item rows with the JavaScript client on the same fixture copy. Done when that row diff is empty. Oracles: [`schemaTest.js`](test/tests/schemaTest.js), [`dbTest.js`](test/tests/dbTest.js), [`itemTest.js`](test/tests/itemTest.js).

## Phase C. Search and duplicates

The same item-id sets as `Zotero.Search` and `Zotero.Duplicates`. The SQL string may differ. One statement per search. Parameter chunks stay at or under 999 (`MAX_BOUND_PARAMETERS`). Run `PRAGMA optimize=0x10002` on open, as `db.js` does.

- [ ] **S23.** `_buildQuery` from a condition list, executed on the Phase B database. Source: [`search.js`](chrome/content/zotero/xpcom/data/search.js). Done when ids match [`searchTest.js`](test/tests/searchTest.js) for the simple conditions.
- [ ] **S24.** Condition groups, `resultLevel`, negation, and accent-normalized columns (`nameNormalized` and its siblings). Done when ids match [`advancedSearchTest.js`](test/tests/advancedSearchTest.js).
- [ ] **S25.** `getSearch` / `addToSearch`, plus duplicates over real rows, including one ISBN query for books. Done when the library blocks of [`searchQueryTest.js`](test/tests/searchQueryTest.js) and [`duplicatesTest.js`](test/tests/duplicatesTest.js) match.
- [ ] **S26.** Store rows in the item cache. Build an item-shaped value for a window of rows, which is what the virtualized table draws. Done when `getAll` with ids does not construct every item object, and `toJSON` for a loaded row still matches S13.

## Phase D. Full text

`fulltext.sqlite` stays a rebuildable FTS5 database (`user_version` 2). Rebuild when `localUserKey` changes, because item ids are reused when `zotero.sqlite` is recreated. `.zotero-ft-cache` stays the extracted text. `pdfMaxPages` and the character flush budget still apply. PDF and EPUB bytes still come from the document worker.

- [ ] **S27.** Create and rebuild `fulltext.sqlite` under those rules. Source: [`fulltext.js`](chrome/content/zotero/xpcom/fulltext.js). Done when a recreated main database does not keep a stale index.
- [ ] **S28.** Index text from `.zotero-ft-cache`. Call the existing document worker for PDF bytes. Done when [`fulltextTest.js`](test/tests/fulltextTest.js) matches on text and page limits.

## Phase E. Localhost server

Port 23119. `Host` is localhost, `127.0.0.1`, or `[::1]`. Browser-like requests send `Zotero-Allowed-Request`. Writes echo `Zotero-Server-ID`. Versions in local API responses are local versions. Record with `app record --http` against a test database on the record copy. One route at a time.

- [ ] **S29.** Bind, and enforce the header rules. Done when a foreign `Host` is dropped and a browser-like request without the allow header is dropped. A second server on 23119 stays refused.
- [ ] **S30.** `GET /connector/ping`, `GET /api/schema`, `GET /api/itemTypes`. Done when the bodies match the current server on a fixture.
- [ ] **S31.** Read and write one item by key. Done when status codes match [`server_localAPITest.js`](test/tests/server_localAPITest.js) for that route, and the local version is distinct from the sync version.
- [ ] **S32.** Connector `saveItems` / `saveSnapshot`. Translator execution stays the JavaScript engine. Done when [`server_connectorTest.js`](test/tests/server_connectorTest.js) passes for those routes.
- [ ] **S33.** Citing routes return 503 while an integration transaction is in progress. Done when [`server_connectorIntegrationTest.js`](test/tests/server_connectorIntegrationTest.js) agrees on that status. The Word, Windows, and LibreOffice modules stay in their repositories.

## Phase F. Sync

Send `Zotero-API-Version`, `Zotero-API-Key`, `Zotero-Schema-Version`, and `If-Unmodified-Since-Version`. A stale write is 412 and follows the existing delay schedule. A missing version is 428. Batches hold at most 100 objects. Talk to a fake server. The conflict loop depends on the library version before and after the download, so a single saved response is the wrong oracle for it.

- [ ] **S34.** Header builder and 412 / 428 handling against a local fake. Done when [`syncAPIClientTest.js`](test/tests/syncAPIClientTest.js) passes on headers and status codes. Source: [`syncAPIClient.js`](chrome/content/zotero/xpcom/sync/syncAPIClient.js).
- [ ] **S35.** Upload batches of at most 100, then the conflict restart in [`syncEngine.js`](chrome/content/zotero/xpcom/sync/syncEngine.js). Done when a fixture that conflicts once downloads again, and a fixture that keeps conflicting stops on the same schedule.
- [ ] **S36.** WebDAV and Zotero file storage against a local server. Done when [`webdavTest.js`](test/tests/webdavTest.js) and [`zfsTest.js`](test/tests/zfsTest.js) pass.

## Phase G. One Rust process

Finish line 2.

- [ ] **S37.** The process opens the library from Phase B, serves Phase E, syncs from Phase F, and embeds a JavaScript runtime for translators, citeproc-js, the reader, and the note editor. Done when the HTTP surface replays and import, citation, PDF view, and notes still go through those engines.
- [ ] <a id="s38"></a>**S38.** Write down the plugin decision before any change to the `Cu.Sandbox` loader in [`plugins.js`](chrome/content/zotero/xpcom/plugins.js): keep a JavaScript host that still exposes `Zotero.*`, or state that plugins sit outside this goal. Done when that decision is in the repository and the sandbox code is unchanged until then.
- [ ] <a id="s39"></a>**S39.** `app replay` of the HTTP cases at 100% passed and a fallback rate of 0. `app lift` waits until every wired unit’s `gate` has passed. Done when the replay report says so. The window is outside that replay.

## Phase H. Engines

Finish line 3. Finish line 2 still stands if this phase stays open.

- [ ] **S40.** Citations stay citeproc-js. A Rust CSL processor is in play when it matches [`citeTest.js`](test/tests/citeTest.js) and [`bibliographyTest.js`](test/tests/bibliographyTest.js), including CSL-M. Done when those tests pass, or when the repository records a decision to keep citeproc-js.
- [ ] **S41.** A Rust runner for the translator sandbox. Translator bodies stay in `translators/` and keep their Scaffold UUIDs. Done when [`translateTest.js`](test/tests/translateTest.js) and [`importExportTest.js`](test/tests/importExportTest.js) pass (Zotero RDF and MODS by translator UUID).
- [ ] **S42.** The reader and the note editor stay hosted until a replacement matches annotation geometry (page index plus rectangles or paths) and the note HTML contract. Done when [`readerTest.js`](test/tests/readerTest.js) and [`noteeditorTest.js`](test/tests/noteeditorTest.js) pass, or when the repository records a decision to keep hosting them.

## Phase I. Window

Host the current HTML first. Pick a native toolkit after that host exists and Phase B holds.

- [ ] **S43.** Host the current reader HTML and the three-pane React trees (collection tree, virtualized item table, item pane) in a webview shell. Done when those panes render against the Phase B library.
- [ ] **S44.** Compare a native toolkit against virtualized rows, column resize, IME, accessibility (VoiceOver, NVDA, Orca), and menus. Done when the comparison is written down. Oracles: [`itemTreeRowTest.js`](test/tests/itemTreeRowTest.js), [`collectionTreeTest.js`](test/tests/collectionTreeTest.js), [`virtualized-tableTest.js`](test/tests/virtualized-tableTest.js).

## What stays in place through Phase G

Translators, the translate sandbox, bundled CSL styles, citeproc-js, CSL locales, the reader, the document worker, the note editor, SingleFile, plugin `bootstrap.js` sandboxes, and the three word-processor integration modules. Their oracles are the test files named in Phases H and I, plus [`styleTest.js`](test/tests/styleTest.js) and [`pluginsTest.js`](test/tests/pluginsTest.js).
