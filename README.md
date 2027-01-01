# Fizz

iMessage in your terminal, through a [BlueBubbles](https://bluebubbles.app) server.

**Works best in [kitty](https://sw.kovidgoyal.net/kitty/) or
[Ghostty](https://ghostty.org),** where pictures show inline as real pixels.
It runs in any terminal; see [which ones show pictures](#which-terminals-show-pictures).

**At home on [Omarchy](https://omarchy.org):** a widget in the bar with
your unread count and a reply panel, your theme followed live, and a key
to open it. See [On Omarchy](#on-omarchy).

![Fizz showing a conversation with an inline photo, a link with its title, and a reply](docs/main.png)

| Search conversations and message text | Every key, on `?` |
| --- | --- |
| ![The search layer: conversations found by name, the conversations that mention the words with a count each, and matching messages with the words highlighted](docs/search.png) | ![The help screen listing keys by area](docs/help.png) |

These are the built-in demo (`fizz --demo`), which uses made-up
conversations.

- Conversations, contact names, tapbacks, group chats, replies, link titles
- Photos shown inline as real pixels, GIFs that play, and a still frame
  for videos
- [Find a GIF](#finding-a-gif) with `Ctrl+G`, preview it and attach it
  without leaving your draft
- Voice messages that play in place, without another window
- Start new conversations, send text, files and pictures, insert emoji
- Open or save any attachment, copy message text, open links
- Search every conversation and contact by name, and messages by their words
- Folders in the chat list, for conversations you would rather see as one
  row: daily reports from several numbers, sign-in codes, a project
- New messages arrive live, with desktop notifications
- One-time codes are picked out of messages, ready to copy
- Copy just the link, email address, phone number or reference out of a
  message, without the rest of it
- On [Omarchy](https://omarchy.org): a bar widget showing unread
  conversations, where you can read and reply without opening Fizz
- Follows the current Omarchy theme and re-colours itself when you switch;
  uses your terminal's colours everywhere else

## Getting started

Start to finish, this takes a few minutes.

### 1. Have a BlueBubbles server

Fizz is only the screen; the messages come from a Mac running
[BlueBubbles Server](https://bluebubbles.app), signed in to your
iMessage account. If you already use BlueBubbles on a phone or desktop, you
have this. You need two things from it:

- **Its address,** as reachable from the computer you will run Fizz on. Any
  of these works:
  - a name or IP address on the same network: `http://my-mac:1234` or
    `http://192.168.1.50:1234`
  - its Tailscale name, which also works away from home, written the same
    way: `http://my-mac:1234`
  - the proxy URL shown in the server app: `https://….trycloudflare.com`
    (this one changes whenever the server restarts)
- **Its password,** from BlueBubbles Server > Settings.

### 2. Install Fizz

```sh
curl -fsSL https://raw.githubusercontent.com/eehkay/fizz/main/install.sh | sh
```

That downloads a ready-made `fizz` for your computer, checks it against its
published checksum, and puts it in `~/.local/bin`. It needs no
administrator rights and installs nothing else. There are downloads for
Linux (Intel/AMD and ARM) and for Apple Silicon Macs; the Mac one is built
but has had little testing.

If typing `fizz` afterwards says "command not found", add `~/.local/bin` to
your `PATH`. To read the script before running it, it is
[`install.sh`](install.sh) in this repository.

#### From source

If you would rather build it, or there is no download for your machine, you
need Rust (<https://rustup.rs>, or `mise use -g rust` on Omarchy):

```sh
git clone https://github.com/eehkay/fizz.git
cd fizz
cargo install --path .
```

This puts `fizz` in `~/.cargo/bin`. The first build takes a few minutes.

### 3. Look around without a server (optional)

```sh
fizz --demo
```

The demo uses made-up conversations and works offline. To try the GIF
picker without an API key, press `Enter` to open a chat, then `Ctrl+G`.
Type `sun`, use the arrows to choose a scene and press `Enter` to attach
it. With the message box empty, `Backspace` removes the attachment.

Press `Esc` to return to the chat list, `?` for help and `q` to quit.

### 4. Connect it to your server

```sh
fizz setup
```

It asks for the address and password from step 1. The password shows as
dots while you type it:

```
Server address:  http://my-mac:1234
Server password: ••••••••••

Checking http://my-mac:1234 … connected (BlueBubbles 1.9.9 on macOS 15.5).
Saved to ~/.config/fizz/env, readable only by you.
```

If the connection fails, Fizz explains what went wrong and lets you
retry or save the details anyway.

**Optional GIF search.** First-run setup and `fizz setup` both offer
[GIF search](#finding-a-gif) after saving your server details. Paste your
own [KLIPY app key](https://partner.klipy.com/) or press `Enter` to skip.
The key appears as dots. On later runs, `Enter` keeps your existing key.
If you set `KLIPY_API_KEY` in the environment, Fizz skips this prompt.

After a successful connection, `fizz setup` runs a fuller test. Look for
these lines in the output.

```
Messages ok
Contacts 240
Live     ok
```

The contacts number is how many are in the Mac's address book. Run
`fizz setup` again to change your server address, password or GIF key.
Press `Enter` at each prompt you want to leave unchanged. To enter the
server details by hand, see [`env.example`](env.example).

### 5. Open it

```sh
fizz
```

Your conversations load, newest first. `?` shows every key. The essentials:
arrows to move, Enter to open a chat and type, Enter again to send, Esc to
go back, `n` for a new conversation.

Fizz works best in kitty or Ghostty; see
[which terminals show pictures](#which-terminals-show-pictures).

### 6. Make it yours (all optional)

- `fizz config` opens the settings: notifications, colours, clock, picture
  sizes and more. See [Settings](#settings).
- Install `ffmpeg` for video stills and for playing and recording voice
  messages (`mpv` plays them too), `wl-clipboard` to paste pictures with
  Ctrl+V, and `notify-send` (libnotify) for notifications. Fizz works
  without them and uses each one if it is there.
- On Omarchy, put Fizz in the bar with `fizz widget install`, and bind a
  key to open it: see [On Omarchy](#on-omarchy).
- Elsewhere, add it to your app launcher: see
  [App launcher entry](#app-launcher-entry).
- Tapbacks, edits and the like need the server's Private API helper: see
  [Private API helper](#private-api-helper-optional).

### Or let an AI assistant do it

If you use Claude Code or a similar coding assistant, clone the repository,
open the assistant in that folder and say:

> Install Fizz for me following AGENTS.md, then help me connect it to my
> BlueBubbles server.

[`AGENTS.md`](AGENTS.md) tells it the steps and the ground rules: ask you
for the server details, never send a message as a test, and keep your
conversations private.

## On Omarchy

Fizz was built on Omarchy, and three things are specific to it.

![The Fizz widget in the Omarchy bar: an unread count beside the icon, and a panel listing recent conversations](docs/widget.png)

**A widget in the bar.** One command puts Fizz in the Omarchy bar:

```sh
fizz widget install          # or: fizz widget install left | center | right
```

You get an icon with the number of unread conversations. Click it for a
panel of recent conversations where you can read the last few messages and
reply, without opening Fizz; right-click opens Fizz itself. Try it with
made-up conversations first using `fizz widget install --demo`. Details
are under [Bar widget](#bar-widget-omarchy).

**Your theme, live.** Fizz takes its colours from the current Omarchy
theme and re-colours itself within a second when you switch, in the app
and in the widget. See [Colours](#colours).

**A key to open it.** Bind a key that opens Fizz, or brings it forward if
it is already open:

```lua
-- in ~/.config/hypr/bindings.lua
o.bind("SUPER + SHIFT + U", "Messages (Fizz)", { tui = "fizz", focus = true })
```

See [App launcher entry](#app-launcher-entry) for the launcher icon.

## Starting up

Fizz opens showing the chat list and conversations from last time straight
away, with "connecting" in the bottom corner, and brings them up to date
as the server answers (usually well under a second). If the server cannot
be reached you still see what was there, marked offline.

Conversations open the same way. Fizz keeps the messages it has seen in
its database on this computer, shows a conversation from there the moment
you open it, and then lets the server's copy correct anything that has
changed. With the server out of reach, what is kept can still be read.

What is kept:

- every message that arrives while Fizz is open, and on starting, the ones
  that arrived since it last was (reaching back a week the first time);
- each page of older history you scroll to.

Fizz only shows a stretch of a conversation from the database when it knows
nothing is missing inside it; anything else it asks the server for, as
before. A message edited, unsent or deleted on another device while Fizz
was closed is put right when that part of the conversation is next on
screen with the server reachable.

All of this is readable only by you. Set `remember = false` under
`[startup]` to turn it off: the kept conversations and the last-session
file are removed, and Fizz waits for the server before showing anything.

## Stats

Press `i` (or `F2` while typing) for a live panel showing:

- **Server:** its address and version, whether the Private API helper is
  connected, the state of the live connection, and the catch-up poll
- **Latency:** how long the last request took, the typical and slowest
  times, and a bar chart of recent requests
- **Fizz:** version, uptime, CPU and memory use, how pictures are being
  drawn
- **Data:** conversations loaded and searchable, contacts, cache size
- **Selected message:** who sent it, exact sent, delivered and read times,
  its attachments and its ID. Select a message with `Tab` first.

## Updating

Fizz checks now and then whether a newer version is out, and shows a banner
across the top of the app when there is one. To install it:

```sh
fizz update
```

Then quit Fizz and open it again. `fizz update --check` only looks.

### What's new

Each version's changes, and how to use them, are in
[CHANGELOG.md](CHANGELOG.md). `fizz update` prints the ones it just
installed. In the app, press `w` (or `F3`) to read them, and after an
update Fizz says so once when it starts. `fizz changes` prints the whole
list; `fizz changes --since 0.7.0` prints what came after that version.

How it updates depends on how it was installed, and it works that out
itself:

- **Installed with the script:** it downloads the new release for your
  computer, checks it against its checksum, and replaces itself.
- **Built from source:** it pulls the new code into the folder you cloned,
  rebuilds, and shows what changed. Keep that folder where it is.

Nothing about you or your messages is sent: the check only asks GitHub what
the latest version is. To turn checking off, set `check = false` under
`[updates]` in the settings.

## Commands

```sh
fizz           # open the app (asks for server details if there are none)
fizz setup     # set up BlueBubbles and optionally add a KLIPY key for GIFs
fizz check     # test the connection without opening the app
fizz config    # open the settings file in your $EDITOR
fizz update    # install the newest version (--check only looks)
fizz changes   # what's new in each version (--since 0.7.0 for what came after one)
fizz storage   # what Fizz keeps on disk, against each store's limit
fizz contacts maya              # find contacts by name: first name, last name, addresses
fizz contacts maya --json       # the same, as a list for scripts
fizz send +15550100001 "Hi"     # send one message without opening the app (or pipe the text in)
fizz send +15550100001 "Hi" --file photo.jpg    # with a picture or file (--file again for more)
fizz send +15550100001 "Hi" --at "tomorrow 9am" # send later; the Mac sends it
fizz send +15550100001 "Hi" --dry-run           # say what would happen, send nothing
fizz index     # the messages stored for search and for opening at once ("fizz index delete" removes them)
fizz widget    # put Fizz in the Omarchy bar ("install", or "remove")
fizz --demo    # made-up conversations, no server needed
fizz --help    # this list, and the environment variables
```

## Settings

```sh
fizz config     # opens the settings file in your $EDITOR
```

`~/.config/fizz/config.toml` is created on first run with every option and
its default written out, each with a comment. It covers:

- **Updates:** whether to check for new versions, and how often
- **Startup:** whether to remember the last session so it opens instantly
- **Search:** how many years of message text to keep for word search, and
  the most space it may take
- **Codes:** whether to pick out one-time codes, and whether to copy them
  automatically
- **Notifications:** on or off, whether they show the message text, and an
  optional sound
- **Appearance:** theme (`auto`, `terminal`, or a `colors.toml` path), 12 or
  24 hour clock, chat list width, conversation width, mouse on or off,
  blue and green bubbles by service
- **Media:** inline pictures on or off, how large they are drawn, playing
  GIFs, video stills and their size limit, where files are saved, and how
  much the picture and file caches may hold
- Under **GIFs**, add your own [KLIPY app key](#finding-a-gif) to enable
  GIF search.
- **Messages:** default country code for new chats, send method, the emoji
  popup, how often to poll, whether to mark chats read on the server and
  whether to show others when you are typing

Restart Fizz after changing it. A typo does not stop Fizz starting: it says
so in the status line (and in `fizz check`) and uses the defaults.

Remove your KLIPY key before sharing `config.toml`. Fizz keeps the
BlueBubbles server address and password separately in `~/.config/fizz/env`.
Here is an example.

```sh
BB_URL=http://my-mac:1234
BB_PASSWORD=...
```

`fizz setup` writes that file for you. To create it by hand, copy
[`env.example`](env.example) from this repository, which explains both
values and the address forms that work.

## Keys

**Press `?` in the app for the full list** (`F1` while typing a message).
The essentials:

| Where        | Key                         | Does                         |
| ------------ | --------------------------- | ---------------------------- |
| Chat list    | `↑` `↓` / `j` `k`           | Move                         |
|              | `Enter`                     | Open and start typing        |
|              | `n`                         | New conversation             |
|              | `G`                         | New group conversation (capital G) |
|              | `E`                         | [Export the conversation](#exporting-a-conversation) to a file in Downloads (capital E) |
|              | `S`                         | Show what is [waiting to be sent later](#sending-later) (capital S) |
|              | `D`                         | Delete the conversation everywhere (capital D; asks first) |
|              | `/`                         | Search conversations, contacts and message text |
|              | `f`                         | Put the conversation in a folder, or take it out |
|              | `p`                         | Pin the conversation to the top, or unpin it |
|              | `m`                         | Mute the conversation, or unmute it |
|              | `u`                         | Mark the conversation unread (or read, if it is unread) |
|              | `q`                         | Quit                         |
| Writing      | `Enter`                     | Send                         |
|              | `Shift+Enter` or `Ctrl+J`   | New line                     |
|              | `←` `→` `↑` `↓`             | Move through what you are typing (`Ctrl+←` `→` by word); with the box empty, `↑` `↓` scroll the conversation |
|              | `Ctrl+G`                    | [Find and attach a GIF](#finding-a-gif) |
|              | `Backspace`                 | Remove the last attachment when the message box is empty |
|              | `Ctrl+T`                    | [Record a voice message](#voice-messages): `Enter` stops and attaches it, `Esc` discards |
|              | `Ctrl+L`                    | [Send later](#sending-later): type when. On an empty box, show what is waiting |
|              | `:name`                     | Emoji: `:thu`, then `↑` `↓` and `Tab`; or finish it as `:fire:` |
|              | drop a file on the window   | Attach it                    |
|              | `Ctrl+V`                    | Attach a picture from the clipboard |
|              | `Ctrl+R`                    | Try again with a message that failed to send, or with pictures the server was too slow with |
|              | `Tab`                       | Select messages, pictures and files |
|              | `Esc`                       | Back to the chat list        |
| Selecting    | `↑` `↓`                     | Move between messages, pictures, files |
|              | `Enter`                     | Open the picture, video, file, or the link in a message |
|              | `Enter`                     | On a voice message: play it in place. `Enter` or `Esc` stops it; `o` opens it in another app |
|              | `Enter`                     | On a [shared location](#locations-and-contact-cards): open the map |
|              | `s`                         | Save to `~/Downloads`        |
|              | `c`                         | Copy the message's text (`y` works too) |
|              | `C`                         | Copy one piece of it: a code, link, email address, phone number or reference (capital C) |
|              | `R`                         | Reply to that message (capital R; helper) |
|              | `r`                         | React with a tapback (needs the Private API helper) |
|              | `e`                         | Edit a message you sent (helper; within about 15 minutes) |
|              | `f`                         | Forward the message's text, or the selected picture or file |
|              | `u`                         | Unsend a message you sent (helper; within about 2 minutes) |
| Anywhere     | `?` / `F1`                  | Help                         |
|              | `Ctrl+Y`                    | Copy the latest one-time code that arrived |
|              | `i` / `F2`                  | Stats (see below)            |
|              | `w` / `F3`                  | What's new in each version, and how to use it |
|              | `Ctrl+C`                    | Quit                         |

The mouse works too: click a conversation to open it, wheel to scroll, click
a picture or file to open it, click a voice message to play it, click a
message to select it.

## Search

Press `/` in the chat list. A search layer opens over the app with one box
and three kinds of result:

- **Conversations:** every conversation on the server, however old, by
  name, group name, member or phone number, plus contacts you have never
  messaged (choosing one starts a new conversation).
- **Mentioned in:** the conversations your words appear in, the one with
  the most matching messages first, each with its count. Enter opens that
  conversation at its newest match.
- **Messages:** messages containing the words you typed, newest first, with
  the words highlighted and a count of how many there are in all. Several
  words must all appear, and each matches from its start, so "tomor" finds
  "tomorrow". Enter opens the conversation at that message, with the
  history around it; `End` returns to the latest messages.

Up and Down move, Tab jumps to the next section, Enter opens, Esc closes.
Pressing `/` again brings back your last search; `Ctrl+U` clears it.

## Sending later

Type a message and press `Ctrl+L` instead of `Enter`. Fizz asks when, and
shows what it takes your answer to mean as you type:

| You type | It goes |
| --- | --- |
| `9am`, `5:30pm`, `21:15`, `noon` | The next time the clock says that |
| `tomorrow`, `tomorrow 8:30`, `tonight` | That day (at 9 in the morning if you give no time) |
| `fri`, `monday 2pm` | The next such day |
| `dec 25`, `12/25 8am`, `2027-01-02 10:00` | That date |
| `in 20m`, `in 2 hours`, `3d` | That long from now |

`Enter` schedules it and `Esc` goes back to the message. The message box
then says when the next one goes. `Ctrl+L` on an empty box, or capital `S`
in the chat list, lists everything waiting, soonest first: `x` takes one
back, and `Enter` opens its conversation.

- The message is left with the BlueBubbles Server, which sends it. Fizz
  need not be running when the time comes, but the Mac must be on; one
  whose time passes while the server is down is listed as not sent.
- Text only: no files, and not as a reply.
- Messages scheduled from another BlueBubbles app show in the same list.

## Exporting a conversation

Capital `E` on a conversation in the chat list writes all of it to a
Markdown file in your Downloads folder (or wherever `downloads` in the
settings points), named after the conversation and the date. It reads as
plain text anywhere: a heading for each day, then who said what and when,
with tapbacks under their message, replies quoting what they answer, and
pictures and files by name (the files themselves are not copied). The
whole history is fetched from the server, so a long conversation takes a
moment; the status line counts along. Only you can read the file.

## Folders

Conversations you would rather not see one by one (a handful of numbers
that all send the same daily report, sign-in codes, a project) can be put
in a folder. A folder is one row in the chat list, showing how many
conversations are in it and how many are unread.

![The chat list with a folder row marked by a triangle, and the folder chooser open over it](docs/folders.png)

- **Put a conversation in one:** `f` on it in the chat list. Type to find
  a folder or to name a new one, and press Enter.
- **Look inside:** Enter on the folder. The list shows its conversations;
  the first row, Left or Backspace goes back out.
- **Take one out, or move it:** `f` on it again.

Good to know:

- A folder sits in the list where its newest message puts it, and carries
  the unread dot while anything in it is unread.
- It exists for as long as something is in it: take the last conversation
  out and the folder goes. To rename one, move its conversations to a
  folder with the new name.
- Search still finds everything, and opening a conversation from search
  shows it in its folder.
- New messages in a folder notify as usual.
- Folders are Fizz's own, kept in its database on this computer. Messages
  on your phone and Mac still lists those conversations separately. The
  bar widget shows the same folders.

## Pinning, muting and marking unread

Three more keys in the chat list, each pressed again to undo:

- **`p` pins** a conversation to the top of the list. Pinned ones stay
  there, in the order you pinned them, whatever arrives elsewhere, and
  show `▴` beside their time. One that is also in a folder is listed in
  both places.
- **`m` mutes** a conversation: no notification or sound for it, and it
  is left out of the unread count (the bar widget's included). It still
  gets its unread dot, in grey, so you can see there is something there.
- **`u` marks** a conversation unread, to come back to. It stays unread
  until you open it, or read something newer in it on another device.
  On a conversation that is unread already, `u` marks it read instead.
  With the Private API helper connected, marking read or unread is passed
  on to the Mac, so your phone follows.

Like folders, pins and mutes are Fizz's own, kept on this computer. The
bar widget shows them too.

### Searching message text

The server cannot search by words itself, so this part works from the text
of your whole history, downloaded to this computer. It is off until you
press `Ctrl+B` in the search layer.

- **What it stores:** the text of each message, who sent it and when, in
  Fizz's database (`~/.local/share/fizz/fizz.db`), readable only by you.
  No pictures or files.
- **How big:** roughly 14 MB for every 100,000 messages.
- **It stays in step:** an edited message is found by its new text, and an
  unsent one stops being found.
- **How long:** it downloads in the background, newest first, a few hundred
  messages at a time so the app stays responsive. Half a million messages
  takes around half an hour, and you can search what has arrived so far.
  After that it only adds new messages.
- **Limiting it:** by years or by size; see [Storage limits](#storage-limits).
- **Checking or removing it:** `fizz storage` shows what it uses;
  `fizz index delete` removes it and turns it off.

## New conversations

Press `n` in the chat list and type a name, a phone number or an email
address. Contacts come from the Mac's address book. If you already have a
conversation with that person it opens; otherwise a new one is created when
you send its first message. On some macOS versions the server can only
create a chat with the Private API helper connected (see below). Numbers typed without a country code get the default one from the settings
file (`+1` unless changed); a leading `+` is always respected.

For a group, press `G` (capital) instead. Type a name and press Enter to add
that person, and repeat for each one. Once there are two, a "Start the
group" row appears at the top of the list whenever nothing is typed: press
Enter on it, then write the first message, which is what creates the group.
Backspace on an empty line removes the last person added.
Creating a group needs the server's Private API helper.

## Pictures, video and files

Pictures show inline, and GIFs play in place in kitty and Ghostty (the
first frame elsewhere). They play while the Fizz window is focused, up to
six at a time in a conversation; `animate_gifs = false` under `[media]`
shows stills instead. Videos up to 40 MB show a still frame (needs
`ffmpeg`); larger ones and other files show as a named row.
Opening one hands it to whatever app your desktop uses for that type (via
`xdg-open`, or `open` on macOS). HEIC pictures arrive already converted to
JPEG, so any viewer can show them.

### Voice messages

A voice message shows as a row with its length, `▶ Voice message  0:12`.
Select it and press Enter, or click it, and it plays right there: no other
window opens, and the row counts along (`■ Voice message  0:04 / 0:12`).
Enter again, or Esc, stops it. One plays at a time, and it stops if you
open another conversation. Sound files people attach (an MP3, say) play the
same way, under their own names.

- Playing needs `mpv` or `ffplay` (part of `ffmpeg`) installed; on macOS
  the built-in `afplay` does. With none of them, Enter opens the voice
  message in your desktop's own player instead, as `o` always does.
- The length comes from `ffprobe`, also part of `ffmpeg`. Without it the
  row shows the size instead, and still plays.
- Voice messages are fetched as the conversation opens, so they start at
  once. They are kept with the other downloaded files, within the same
  limit (`fizz storage`).
- Fizz does not show the transcript an iPhone does.

To record one, press `Ctrl+T` while writing and talk. The message box
counts along (`● Recording  0:04`). `Enter` stops and attaches it, `Esc`
throws it away, and nothing is sent until you press `Enter` again;
`Backspace` on an empty box removes it instead.

- Recording needs `ffmpeg`, and uses the system's default microphone.
- With the server's Private API helper connected it arrives as a voice
  message, the kind that plays in the conversation on an iPhone. Without
  the helper it is sent as an ordinary sound file, which plays just the
  same.
- A recording stops by itself after ten minutes, and is thrown away if
  you leave the conversation while it is running.

### Locations and contact cards

A location someone shares shows as `◎ Location` with the place's name, or
its coordinates for a dropped pin. Select it and press Enter, or click it,
to open the map in your browser. A contact card shows as `☺` with the
person's name and first number; Enter opens it in your desktop's contacts
app. On either, `c` copies what it says, and capital `C` copies one part
of it: the map link, a phone number, an email address.

Fizz reads these as a conversation opens. It does not send your own
location, which a terminal has no way to know.

### Which terminals show pictures

Drawing real pixels is up to the terminal, so this is the one thing that
differs from one to the next. Fizz picks the best method available by
itself; there is nothing to configure.

| Terminal | Pictures |
| --- | --- |
| kitty, Ghostty | Real pictures, best quality. **Recommended.** |
| foot, WezTerm | Real pictures (sixel) |
| iTerm2 | Real pictures |
| Alacritty and most others | Coarse coloured blocks |
| Anything, inside tmux | Coarse coloured blocks |

`fizz check` says which of these you have. Where pictures are blocks, Enter
on one still opens the real thing in your image viewer. Fizz does not
install a terminal for you.

## Finding a GIF

Press `Ctrl+G` while writing to browse trending GIFs or type a search
like `happy dance`. Your draft stays in place. Previews animate in kitty
and Ghostty when `animate_gifs` is on. Other terminals show a still.

| In the picker | What it does |
| --- | --- |
| Arrow keys | Move between previews |
| `PageDown` / `PageUp` | Browse the next or previous page of results |
| `Ctrl+U` | Clear the search and return to trending GIFs |
| `Esc` or `Ctrl+G` | Return to your draft without attaching anything |
| `Enter` | Download the selected GIF and attach it to your draft |

**Press `Enter` again in the message box to send.** Fizz sends the GIF
as a file, followed by any text you wrote. If you're starting a new
conversation, send a text first. The GIF stays attached for the next
message.

### Setting up GIF search

Get your own app key from the [KLIPY Partner Panel](https://partner.klipy.com/)
and enter it when you run `fizz setup`. Without a key, `Ctrl+G` shows setup
instructions. You can still [try the picker offline](#3-look-around-without-a-server-optional)
or [attach a GIF from your computer](#sending-files).

To add the key by hand, run `fizz config` to open
`~/.config/fizz/config.toml`. Fill in the key under `[gifs]`, or add
the section if it's missing.

```toml
[gifs]
klipy_api_key = "your-app-key"
```

Save and restart Fizz. Keep the key private. Fizz checks `KLIPY_API_KEY`
in the environment first, then `klipy_api_key` in the settings, then the
separate `~/.config/fizz/klipy-key` file.

### What KLIPY receives

With a key configured, Fizz asks KLIPY for trending GIFs when you open
the picker. After a short pause in typing, it sends the words in the
picker's search box. Your message draft, contacts and conversation
history stay out of those requests.

Previews stay in memory. Fizz keeps the selected GIF in a temporary file
so you can [retry a failed send](#when-a-message-fails-to-send). It removes
the file after a successful send, when you remove the attachment or
when Fizz exits normally.

## Sending files

Drag files from your file manager onto the terminal window while a
conversation is open. They appear above the message box; Enter sends them,
followed by whatever you typed. This works in any terminal that pastes the
path of a dropped file, which most do. `Ctrl+V` attaches a picture from the
clipboard (Wayland, needs `wl-clipboard`).

## Blue and green bubbles

Your own messages are coloured by how they were sent, as on a phone: blue
for iMessage, green for SMS and RCS. The colours are your theme's own blue
and green, so they change with it. The message box says which kind the next
message will be ("iMessage to Maya", "Text message (SMS) to Dana").

The server records the service on everything you receive and on some of
what you send; for the rest Fizz goes by the neighbouring messages in the
conversation. Set `service_colors = false` under `[appearance]` to use the
theme's accent colour for everything instead.

## One-time codes

When a message arrives that reads like a verification code ("Your code is
482913"), Fizz picks the code out:

- the desktop notification leads with the code, so you can read it off
  without opening anything
- `Ctrl+Y`, from anywhere in Fizz, copies the most recent one
- in the conversation it is shown beneath the message; select the message
  and press `C` (capital) to copy just the code (`C` then `Enter` if the
  message holds something else to copy as well; see below)

To have codes copied to the clipboard the moment they arrive, set
`auto_copy = true` under `[codes]` in the settings. It is off by default
because it replaces whatever you had copied. `detect = false` turns the
whole thing off.

It looks for digit codes (4 to 8 digits, including forms like `123 456` and
`G-123456`) in messages that mention a code, and stays quiet when unsure.

## Copying part of a message

Someone sends an address to email, a number to call, a link, a booking
reference. `c` copies the whole message; capital `C` copies just the piece:

- select the message (`Tab`, then `↑` `↓`, or click it) and press `C`
- if the message holds one such piece, it is copied straight away
- if it holds several, a short list opens: press a row's number, or move
  with `↑` `↓` and press `Enter`. `Esc` closes it without copying

It picks out one-time codes, links (including a bare `example.com/page`),
email addresses, phone numbers, numbers of four digits or more (an order,
an account, a gate code) and references that mix letters and digits
(`LR-20418`, `WELCOME20`, a tracking number). A word with no digits in it
is picked out when the message says what it is: "your code is: SPRINGVIP",
"use code SAVE", "wifi password: sunflower", "Confirmation: KXJPLM".
Prices, percentages, times, dates and years are left out. Everything is
copied as it was written.

## Forwarding a message

Select a message (`Tab`, then `↑` `↓`) and press `f`. Type a name to find
the conversation to send it to, and press Enter. That conversation opens
with the message's text in its message box, or the selected picture or
file attached, and nothing goes until you press Enter there, so you can add
a word first or change your mind. A message with several pictures forwards
the one selected.

Forwarding a picture or file downloads it from the Mac first, so it needs a
real server rather than the demo.

## When a message fails to send

It stays in the conversation marked "Not sent" with the reason. `Ctrl+R`
sends the most recent failure again without disturbing what you are typing.
To pick a particular one, select it with `Tab`: Enter tries again, `x`
discards it.

If the server could not be reached at all, Fizz retries by itself a couple
of times first, since nothing was sent and there is no risk of a duplicate.
For any other failure it leaves the decision to you, because the message
may have gone through before the connection dropped.

## Notifications

A desktop notification appears for each new message, unless the window is
focused and you are looking at that conversation. Turn them off, or hide
the message text, in the settings file.

For a sound as well, set `sound = "pop"` there for a short bubble pop that
Fizz generates itself, or give it the path of a sound file of your own.
`fizz sound` plays whichever is chosen. It is off by default, since many
desktops already chime for notifications.

## Colours

On Omarchy, fizz reads `~/.local/state/omarchy/current/theme/colors.toml`
and notices theme changes within a second. Elsewhere it uses the terminal's
own palette.

Set `theme` in the settings file to `"terminal"` to always use terminal
colours, or to the path of an Omarchy-style `colors.toml` (`background`,
`foreground` and `accent` are enough). The `FIZZ_THEME` environment variable
does the same for a single run.

## App launcher entry

`contrib/` has a desktop entry and an icon:

```sh
cp contrib/fizz.desktop ~/.local/share/applications/
cp contrib/fizz.svg ~/.local/share/icons/hicolor/scalable/apps/
```

On Omarchy, bind a key to open it (or focus it if it is already open) in
`~/.config/hypr/bindings.lua`:

```lua
o.bind("SUPER + SHIFT + U", "Messages (Fizz)", { tui = "fizz", focus = true })
```

## Bar widget (Omarchy)

On Omarchy, Fizz can sit in the bar: an icon with the number of unread
conversations, and a panel with your recent conversations where you can read
the last few messages and reply.

```sh
fizz widget install          # on the right of the bar
fizz widget install left     # or: left, center, right
```

Running it again with a place moves the widget there. Omarchy's finer
positions can be named with `--section`: `centerBegin`, `centerEnd` or
`tray`.

That writes the widget into `~/.config/omarchy/plugins/eehkay.fizz` and adds
it to the bar. Drag it to move it, like any other bar widget. To try it with
made-up conversations first, use `fizz widget install --demo`; running the
install again without `--demo` switches it to your own messages.
`fizz widget remove` takes it out.

- Click the icon for the panel; right-click opens Fizz itself.
- Click a conversation (or Up/Down and Enter) to open it. That marks it
  read, as opening it in Fizz does.
- Folders show as one row, as in Fizz. Click one (or Enter, or Right) to
  see what is in it; Esc or Left goes back out.
- Type and press Enter to reply. Esc goes back to the list, and again to
  close the panel.
- A message that did not go is marked; click it to try again.

The widget only replies. Starting a conversation means choosing who it goes
to, so that stays in Fizz, a click away. Pictures and files show as a label
(`[Photo]`), and the panel never notifies or makes a sound: that is still
Fizz's job while it is open.

To open the panel from the keyboard, bind a key in
`~/.config/hypr/bindings.lua`:

```lua
o.bind("SUPER + ALT + U", "Messages panel", "omarchy-shell eehkay.fizz toggle")
```

The widget does not talk to your server itself. It starts `fizz bridge`,
which is Fizz without its interface: it prints what the panel shows as lines
of JSON and takes requests the same way (the format is at the top of
`src/bridge.rs`), so the server password stays where it already is and
nothing new holds your messages. One runs for the whole bar, however many
screens it is on.

`fizz update` renews the widget's files along with Fizz. The bar keeps
running the version it first loaded, so if the panel says Fizz and the widget
are different versions, restart the bar with `omarchy restart shell`.

## Private API helper (optional)

BlueBubbles Server can load a helper into the Mac's Messages app, which it
calls the Private API. Fizz works without it. With it, the server can do
things plain AppleScript cannot: tapbacks, replies, edits and unsends,
typing indicators, marking chats read, and creating and deleting chats.

What Fizz uses it for today:

- `fizz check` reports whether the helper is connected.
- Text is sent through it whenever it is connected, and by AppleScript when
  it is not (`send_method = "auto"`, the default). Files always go by
  AppleScript. Set `send_method` to `"apple-script"` or `"private-api"`
  to use one for everything.
- Opening a chat marks it read on the Mac, which clears it on your other
  devices, and `u` in the chat list marks one unread there too.
- Tapbacks: select a message with `Tab`, press `r`, and pick one of the
  six (arrows and Enter, or `1` to `6`). Picking the one you already gave
  removes it.
- Edit and unsend: select one of your own messages with `Tab`, then `e` to
  edit its text (Enter saves) or `u` to unsend it (it asks first). Apple
  sets the time limits: about 15 minutes to edit, about 2 to unsend.
- Replies: select a message and press `R`, type, and Enter sends it as an
  inline reply to that message.
- Typing indicators: you see "is typing…" in the conversation and the chat
  list, and the other person sees yours while you write (`send_typing` in
  the settings turns yours off).
- Groups: start a new group conversation with `G`.
- Deleting: `D` in the chat list deletes the highlighted conversation from
  Messages on the Mac, and from your other devices if Messages in iCloud is
  on. It asks first and cannot be undone.
- Starting a new conversation may need it, depending on the macOS version,
  since creating chats is one of the things the helper is for. If a new
  conversation fails to start, this is the likely reason.

Searching message text does not go through the helper: see
[Searching message text](#searching-message-text).

### Setting it up

This is done on the Mac that runs BlueBubbles Server, and it means turning
off System Integrity Protection (SIP), one of macOS's security layers. The
BlueBubbles documentation compares this to jailbreaking a phone and says to
do it at your own risk. On Apple Silicon Macs it also stops iPhone and iPad
apps from running on that Mac. It suits a Mac that mostly sits there being
a message server; think twice on one you use day to day.

The steps below are a summary of the
[official guide](https://docs.bluebubbles.app/private-api/installation) for
macOS 11 and newer. Follow that page for older macOS, virtual machines and
patched (OpenCore) Macs, which differ.

1. In Terminal on the Mac, allow the helper to be loaded:

   ```sh
   sudo defaults write /Library/Preferences/com.apple.security.libraryvalidation.plist DisableLibraryValidation -bool true
   ```

2. Start the Mac in Recovery mode.

   - **Apple Silicon:** shut down, then hold the power button until
     "Loading startup options" appears. Choose Options, then Continue. On
     recent macOS, hold Left Shift while clicking Continue and keep holding
     it while you enter your password; otherwise SIP may not turn off.
   - **Intel:** save your work, then run these (the Mac restarts at once):

     ```sh
     sudo nvram internet-recovery-mode=RecoveryModeDisk
     sudo reboot recovery
     ```

3. In Recovery, open Utilities > Terminal and run:

   ```sh
   csrutil disable
   ```

   Then choose Restart from the Apple menu.

4. In BlueBubbles Server's settings, turn on **Private API**, and press the
   refresh button in the **Private API Status** box to confirm it loaded.
   If it does not, quit and reopen the server with the switch on.

5. From the machine running Fizz, confirm:

   ```sh
   fizz check
   ```

   It should print `Private API on`. "Enabled, helper not connected" means
   the switch is on but the helper did not load, which usually means SIP
   is still on (`csrutil status` on the Mac tells you).

## Storage limits

```sh
fizz storage    # what each store is using, and its limit
```

Fizz keeps three things that can grow, and each has its own limit in the
settings. When a size limit is reached, the least recently used things go
first. Limits are applied when Fizz starts and every quarter of an hour
while it is open.

| Store | What it is | Limits | Defaults |
| --- | --- | --- | --- |
| Messages | The conversations Fizz keeps, and the text of all history if you turned on word search | `years` and `max_mb` under `[search]` | everything, no size limit |
| Pictures | A small copy of each picture you scroll past, and GIFs | `picture_cache_mb` under `[media]` | 150 MB; unused for 90 days |
| Files | Things you open or save, and videos fetched for a still | `file_cache_mb` and `file_cache_days` under `[media]` | 250 MB; unused for 14 days |

Messages are small: roughly 14 MB for every 100,000 as text for search,
and about 120 bytes more for each one kept whole. So they are unlimited
unless you say otherwise. With `years` set, older messages are removed as
they age out; with `max_mb` set, the oldest go first. The search screen
shows how far back word search reaches. Loosening a limit later lets the
download of older history carry on from where it stopped.

The caches hold nothing that cannot be fetched again: anything trimmed
comes back from the server the next time it is needed.

## What Fizz keeps on your computer

| What | Where |
| --- | --- |
| Server address and password | `~/.config/fizz/env` |
| Settings, including the optional KLIPY key saved by setup | `~/.config/fizz/config.toml` |
| Database: read markers, folders, the conversations kept for opening at once, and the text of all history if you turned on word search | `~/.local/share/fizz/fizz.db` |
| The chat list and last few conversations, for instant startup | `~/.local/state/fizz/snapshot.json` |
| Picture thumbnails, GIFs, opened files | `~/.cache/fizz/` |

The database is ordinary SQLite, unencrypted and readable only by you,
which is how Messages keeps its own database on a Mac. Anything under
`~/.cache/fizz` can be deleted at any time.

## Good to know

- Sending works without the BlueBubbles Private API, using the server's
  AppleScript method; with the helper connected, text goes through that
  instead. Tapbacks, replies, edits, unsending, typing indicators, new
  groups, deleting chats and marking chats read all need that API, and
  work once it is connected.
- The Mac decides at each send whether a message goes as iMessage or as a
  text (SMS or RCS); Fizz has no say. Where a conversation has used both,
  the reply box says what the last message went as rather than guess the
  next.
- Unread dots follow your other devices. Messages records when each
  message was read, whichever device it was on, and Fizz goes by that: a
  conversation you read or answer on your phone stops being unread here
  and in the bar widget, usually within seconds. Fizz asks about each
  unread conversation soon after it arrives and then less and less often,
  so one left unread for hours may take up to ten minutes to catch up.
- The other way round, opening a conversation in Fizz marks it read on
  the Mac and your other devices. That needs the Private API helper
  (`mark_read` in the settings turns it off). Fizz also keeps its own note
  of what you have opened, in its database, so conversations stay read
  across restarts without the helper.
- Shrunken copies of pictures are cached in `~/.cache/fizz/thumbs`; delete
  the folder any time. Failures are noted in `~/.cache/fizz/fizz.log`.
- Opened files (and videos fetched for their still) are kept in
  `~/.cache/fizz/files` for two weeks, then removed.
- Inside tmux, pictures show as coloured blocks rather than real pixels.
- A file the Mac itself never downloaded from iCloud can't be fetched;
  fizz says so when you try.

## Licence

[MIT](LICENSE). Fizz is an independent project, not affiliated with
BlueBubbles or Apple. iMessage is a trademark of Apple Inc.
