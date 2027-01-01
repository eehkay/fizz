# Notes for AI assistants

This file is for coding assistants (Claude Code, Codex and the like) asked
to install, set up or change Fizz. People should read `README.md`.

Fizz is a terminal client for iMessage. It talks to a BlueBubbles Server
running on a Mac that the user controls; it has no service of its own.

## Installing it for someone

1. Decide how to install it. To just use Fizz, run the install script,
   which downloads a prebuilt binary to `~/.local/bin` and needs no Rust:

   ```sh
   sh install.sh
   ```

   To build it instead (wanted if they mean to change the code, or if
   there is no download for their platform), check `cargo --version`; if
   Rust is missing, ask before installing it (`mise use -g rust` on
   Omarchy, rustup elsewhere), then:

   ```sh
   cargo install --path .
   ```

   which puts `fizz` in `~/.cargo/bin`.
2. Confirm `fizz --version` runs. If not, the folder it went to is missing
   from `PATH`.
3. Server details. Fizz needs the address of the user's BlueBubbles Server
   and its password. **Ask the user for both. Do not guess, scan the
   network, or search their files for them.**
   - Best: have the user run `fizz setup` themselves. It prompts for both
     values, so the password never passes through you.
   - If they ask you to write the file instead, it is
     `~/.config/fizz/env`, in the format shown in `env.example`, with mode
     `600`. Do not echo the password back or leave it in shell history or
     logs. Never write it anywhere inside this repository.
4. Verify with `fizz check`. Success prints `Messages ok` and `Live ok`.
   "can't reach the server" means the address is wrong or unreachable from
   this machine, not that Fizz is broken.
   `fizz check` also reports whether this terminal can show pictures.
   Fizz works best in kitty or Ghostty; in other terminals pictures show as
   coloured blocks. Mention that, but do not install a terminal unasked.
5. Optional extras, used only if present: `ffmpeg` (video stills, and
   playing and recording voice messages and showing their length; `mpv`
   plays them too),
   `wl-clipboard` (pasting pictures), `notify-send` from libnotify
   (notifications). Offer them; do not install without asking.
6. Optional launcher entry: copy `contrib/fizz.desktop` to
   `~/.local/share/applications/` and `contrib/fizz.svg` to
   `~/.local/share/icons/hicolor/scalable/apps/`. On Omarchy, a key binding
   goes in `~/.config/hypr/bindings.lua`; the README has the line. Check
   the key is free first and back the file up.
7. Optional bar widget, on Omarchy only: `fizz widget install` adds an icon
   with the unread count and a panel for reading and replying. It changes
   the user's bar, so offer it rather than doing it unasked.
   `fizz widget install --demo` shows made-up conversations instead, and
   `fizz widget remove` takes it out.

## Updating it for someone

`fizz update` does everything, whichever way Fizz was installed: a script
install downloads the new release and replaces itself; a source build pulls
into its clone, rebuilds and reinstalls (so that clone must stay where it
is). `fizz update --check` only reports.

## Releasing a new version

In `CHANGELOG.md`, rename `## Unreleased` to the version and date
(`## 0.9.0 — 2026-12-02`). Bump `version` in `Cargo.toml`, commit, then
push a matching tag (`git tag v0.9.0 && git push origin v0.9.0`). The
release's notes are that section of the changelog. The Release workflow builds
each platform and publishes the downloads; script installs then see the
update banner. Do this only when the owner asks for a release.

## Rules that matter

- **Never send a message to test something.** Sending reaches real people
  from the user's own number. The same goes for starting a conversation or
  sending a file. Only do it when the user asks for that specific send.
- **`fizz send` is sending too.** It sends one message from the command
  line, and with `--at` leaves one with the server to go later. Only ever
  try it as `fizz send --demo`, which prints the message and sends
  nothing; `--dry-run` sends nothing either, but asks the real server
  who the person is. `fizz contacts` prints the user's contacts: use
  `fizz contacts --demo` unless the user asks for a lookup.
- **Scheduling is sending.** `Ctrl+L` leaves a message with the server to
  go out later, from the user's own number. Never schedule one to test
  something, on the real server or with `curl`; the demo keeps its own
  list and sends nothing.
- **Do not record.** `Ctrl+T` records from the user's microphone. In the
  demo's `--snapshot` and in the tests it only keeps time
  (`--keys "Enter Ctrl+T"`); do not run it in `fizz --demo` or against
  the real server.
- **An export is the user's messages.** Capital `E` writes a whole
  conversation to a file in Downloads. Only do it in the demo (which
  writes a made-up one: remove it afterwards), and do not read an export
  the user made.
- **Do not play the user's voice messages.** In the demo, the voice
  message is a few made-up notes, and `--snapshot` shows one playing
  without making a sound (`--keys "Enter Tab k k k k Enter"`).
- **Messages are private.** To look at the interface, use the demo, which
  has made-up conversations: `fizz --demo` to run it, or
  `fizz --snapshot 120x36` to print one frame as plain text (useful,
  since you cannot drive a full-screen terminal app directly). Add
  `--search <words>` for the search layer, or `--keys "j j f S Enter"`
  to press keys first: each is one character or a key's name (Enter,
  Esc, Tab, Up, Down, Left, Right, Backspace, Space, or `Ctrl+` and a
  letter). The demo starts in
  the chat list, and nothing typed into it goes anywhere. Do not
  capture or print the user's real conversations.
- **`fizz bridge` prints the user's messages.** It is what the bar widget
  reads: the recent conversations and their text, as JSON on standard
  output. Only ever run it as `fizz bridge --demo`, which uses the made-up
  conversations and cannot send. The same goes for looking at the widget:
  use `fizz widget install --demo`, and do not screenshot the panel while it
  shows real conversations.
- **The database is the user's messages.** `~/.local/share/fizz/fizz.db`
  holds the conversations Fizz has shown them, and the text of all their
  history once they turn word search on. Do not
  read, print or copy it, and do not open it with `sqlite3` to look
  around. `fizz storage`, `fizz index` and `fizz index count <words>`
  report sizes and counts without showing any text.
- **So is the startup snapshot.** `~/.local/state/fizz/snapshot.json`
  holds the chat list and recent conversations from the last run. Treat it
  like the index: do not read, print or copy it.
- **Do not turn off System Integrity Protection** or change BlueBubbles
  Server settings on the Mac unless the user asks; the README explains
  what that costs.
- Preferences are in `~/.config/fizz/config.toml`, created with defaults on
  first run. Unknown keys are rejected, so check names against the
  template in `src/config.rs` before editing it.

## Working on the code

- Anything a user would notice gets a line under `## Unreleased` at the
  top of `CHANGELOG.md`, in the same commit: what it does and the key or
  command that does it, written for the person using Fizz. The app shows
  this file (`w`), as do `fizz changes` and `fizz update`, so keep to its
  shape: `## ` per version, `- ` per change, `**bold**` for the change's
  name, backticks for keys.

- `cargo test` runs the unit tests; `cargo build` should be warning-free.
- Layout of `src/`:
  - `main.rs`: commands and the event loop
  - `app.rs`: all state and everything that changes it (keys, mouse,
    events from background work)
  - `bridge.rs`: `fizz bridge`, the app's state without its interface, as
    JSON for the bar widget; the format is at the top of the file
  - `widget.rs`: `fizz widget`, which installs the Omarchy bar widget kept
    in `contrib/omarchy-widget` (built into the binary)
  - `cli.rs`: `fizz contacts` and `fizz send`, a lookup and one message
    without the interface
  - `ui.rs`: drawing only
  - `api.rs`: the BlueBubbles REST calls
  - `live.rs`: live updates (socket.io) plus a catch-up poll
  - `images.rs`, `files.rs`: picture thumbnails and video stills;
    opening, saving, attaching, clipboard, notifications
  - `audio.rs`: voice messages and other sound: fetching them ahead,
    their length, playing one in place with a player that opens no
    window (`mpv`, `ffplay`, `afplay`), and recording one with `ffmpeg`
  - `cards.rs`: contact cards and shared locations: reading the vCard
    each arrives as
  - `later.rs`: sending later: reading a time as someone types it, and
    the server's list of what is waiting
  - `export.rs`: a conversation written out as Markdown
  - `config.rs`: server details and the settings file
  - `setup.rs`: `fizz setup`, which asks for the server details (password
    shown as dots), tests them and saves them
  - `theme.rs`: colours, including following the Omarchy theme
  - `codes.rs`: spotting one-time codes in message text
  - `pieces.rs`: everything in a message that can be copied by itself
    (code, link, email address, phone number, reference), for capital C
  - `store.rs`: the SQLite database (tables, whole messages and which
    stretches of each conversation are held complete, search, read
    markers, folders, and the pins, mutes and marked-unread in `flags`)
  - `index.rs`: keeping it in step with the server (catching up, live
    messages, and the download of all history for word search)
  - `storage.rs`: keeping the caches within their limits, and the
    storage report
  - `metrics.rs`: timings and usage for the stats screen
  - `update.rs`: finding a newer release or commit, the banner's source,
    and `fizz update` for both kinds of install
  - `changes.rs`: `CHANGELOG.md`, built in, for `w` and `fizz changes`
  - `model.rs`: the server's data shapes
  - `demo.rs`: the made-up data
- Startup paints from the snapshot first and refreshes behind it, so
  anything shown at launch may be a run old until the server answers.
- A conversation is shown from the database first and confirmed by the
  server (`fetch_messages` in `app.rs`). The database only answers for a
  stretch it holds with nothing missing (`covered` in `store.rs`); keep
  that true when adding a way for messages to get in or out, or history
  will be shown with holes in it. To try a change against real data
  without touching it, run Fizz with `XDG_DATA_HOME`, `XDG_STATE_HOME`
  and `XDG_CACHE_HOME` pointed at a scratch folder holding a copy.
- Server behaviours worth knowing before changing how data is fetched:
  the chat list is built from the newest messages (`/message/query`)
  because the server's own "chats by last message" ordering proved wrong;
  that query takes over a second unless it is bounded by date, so the
  first page asks only for the last three months,
  and link-preview data is only returned by `/message/query`.
- Anything new that sends, deletes or edits must be testable in the demo
  without touching a server.
- A folder's row in the chat list is a made-up `Chat` whose id begins
  `folder:` (and `back:` for the row that leads out of one). They come
  from `visible()` only and are never in `chats`; anything that acts on
  the row under the cursor has to allow for one not being a conversation.
- The bar widget draws only what `fizz bridge` prints. Change the format in
  `bridge.rs` and `contrib/omarchy-widget` together, and raise `VERSION`
  there when a field changes meaning. The Omarchy shell keeps running the
  first version of a widget's files it loaded, so to see an edit, restart
  the shell (`omarchy restart shell`) or install a copy under another id.
