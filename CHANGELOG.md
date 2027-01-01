# What's new in Fizz

Newest first. Press `w` in the app to read this there, or run
`fizz changes`.

## 0.11.0 — 2027-01-01

- **Send from the command line.** `fizz send +15550100001 "On my way"`
  sends one message to a phone number or email address without opening
  the app; leave the text off to pipe it in. `fizz contacts maya` finds
  the people to send to: first name, last name and addresses, separated
  by tabs, or a list for scripts with `--json`. `--file photo.jpg`
  attaches a picture or file, `--at "tomorrow 9am"` sends later (text
  only, into a conversation you already have), and `--dry-run` looks the
  person up and says what would happen, iMessage or SMS, without sending.
  Add `--demo` to either command to try it with made-up people; nothing
  is sent.

## 0.10.0 — 2026-12-21

- **Record a voice message.** Press `Ctrl+T` while writing and talk;
  `Enter` stops and attaches it, `Esc` throws it away, and `Enter` again
  sends it. Recording needs `ffmpeg`. It arrives as a voice message when
  the server's Private API helper is connected, and as a sound file
  otherwise.
- **Send later.** Type a message and press `Ctrl+L` instead of `Enter`,
  then say when: `9am`, `tomorrow 8:30`, `fri 2pm`, `dec 25`, `in 2 hours`.
  The Mac sends it, so Fizz need not be open. `Ctrl+L` on an empty box, or
  capital `S` in the chat list, shows what is waiting; `x` takes one back.
  Text only.
- **Locations and contact cards.** A shared location shows as
  `◎ Location` with its name or coordinates, and `Enter` on it opens the
  map. A contact card shows the person's name and number. On either, `c`
  copies what it says and capital `C` copies one part: the link, a phone
  number, an email address.
- **Export a conversation.** Capital `E` in the chat list writes the whole
  conversation to a Markdown file in Downloads, a heading for each day,
  with tapbacks, replies, and pictures and files by name.
- **GIF picker.** Press `Ctrl+G` while writing to search KLIPY, move with
  the arrows and press `Enter` to attach a GIF. First-run setup and
  `fizz setup` now ask for your own KLIPY app key. Press `Enter` to skip
  or keep the saved key. Try the picker without a key in `fizz --demo`.
- **Stuck pictures no longer hold up the rest.** A picture the server never
  starts sending is given up on after 20 seconds, not 90, and left alone for
  a day rather than tried again each time you open the conversation. It
  shows as `No preview`; `Ctrl+R` tries again.
- **Names in the bar widget after login.** The widget starts before the
  server can always be reached, and used to show phone numbers from then on.
  It now keeps asking for your contacts until it has them, and again every
  hour for new ones. The full app does the same when it starts offline.

## 0.9.1 — 2026-12-05

- **Emoji in the bar widget.** The smiley at the left of the reply box,
  or `Ctrl+E` while typing, opens a picker above it. Type to search,
  arrows and `Enter` to pick one, or click as many as you like. `Esc`
  goes back to typing.
- **Longer replies in the bar widget.** The reply box grows to three
  lines as you type, then scrolls. `Shift+Enter` starts a new line;
  `Enter` still sends. Reinstall the widget with `fizz widget install`
  to get both.
- **Editing is held back where it can't work.** On a Mac with macOS 26,
  BlueBubbles Server 1.x can't edit messages: Messages on the Mac quits
  instead, and nobody sees the change. There `e` now says so, and you
  can edit the message from your phone. An edit the server answers
  without making no longer shows as edited.

## 0.9.0 — 2026-12-02

- **Pin conversations.** Press `p` on a conversation in the chat list to
  keep it at the top, in the order you pinned them. Pinned ones show `▴`
  beside their time. `p` again unpins.
- **Mute a conversation.** Press `m` in the chat list. A muted
  conversation sends no notification or sound and is left out of the
  unread count, the bar widget's included. Its unread dot turns grey
  instead of going away. `m` again unmutes.
- **Mark as unread.** Press `u` in the chat list to mark a conversation
  unread, to come back to. It stays that way until you open it, or read
  something newer in it on another device. On an unread conversation, `u`
  marks it read. With the Private API helper connected, the Mac is told
  too.
- **Forward a message.** Select a message (`Tab`, then `↑` `↓`) and press
  `f`. Type a name, press Enter, and that conversation opens with the
  text, or the selected picture or file, in its message box. Nothing is
  sent until you press Enter there.
- **What's new, in the app.** Press `w` to read this list. After an
  update, Fizz says so once at startup.
- The bar widget shows pinned and muted conversations. Reinstall it with
  `fizz widget install` if it says it is a different version.

## 0.8.1 — 2026-11-29

- Capital `C` now finds codes with no digits in them when the message
  says what they are: "your code is: SPRINGVIP", "wifi password:
  sunflower", "Confirmation: KXJPLM".

## 0.8.0 — 2026-11-29

- **Copy part of a message.** Select a message and press capital `C` to
  copy just the useful piece: a one-time code, link, email address, phone
  number or reference. If there are several, a list opens: press a row's
  number, or `↑` `↓` and Enter.

## 0.7.0 — 2026-11-28

- **Voice messages play in place.** Select one and press Enter (or click
  it); Enter or `Esc` stops it, and `o` opens it in another app. Needs
  `mpv` or `ffmpeg`.
- The bar widget shows your folders, and you can open one to see what is
  in it.

## 0.6.0 — 2026-11-23

- **Folders.** Press `f` on a conversation in the chat list to put it in
  a folder: type a name to make a new one or find an existing one. A
  folder is one row in the list; Enter opens it, and Left or Backspace
  goes back out.
- **Conversations open at once.** Fizz keeps messages on this computer
  and shows them straight away, then checks with the server.
- Unread marks follow your other devices: read a conversation on your
  phone and it stops being unread here too, usually within seconds.
- The message box no longer guesses whether the next message goes as
  iMessage or text; it says what the last one went as.
- Text goes through the Private API helper whenever it is connected
  (`send_method = "auto"`), and by AppleScript when it is not.
- Many smaller fixes from a review of the whole program.

## 0.5.0 — 2026-11-21

- **Opens instantly.** Fizz shows the chat list and recent conversations
  from last time while it reconnects.
- **Bar widget for Omarchy.** `fizz widget install` adds an icon with
  your unread count, and a panel for reading and replying.
  `fizz widget install --demo` tries it with made-up conversations.
- **Search shows where words appear.** Between conversations found by
  name and the messages themselves, search lists the conversations the
  words appear in, with how many times. `Tab` jumps between sections.
- `fizz setup` shows the password as dots, tests the details before
  saving them, and says which one was wrong.
- Size limits for each cache (pictures, files and search text), set with
  `fizz config`. `fizz storage` shows what each uses.

## 0.4.0 — 2026-11-20

- **GIFs play** in the conversation.
- The arrow keys move through the message you are writing
  (`Ctrl+←` `→` by word); with the box empty, `↑` `↓` scroll the
  conversation.

## 0.3.0 — 2026-11-20

- **Blue and green bubbles.** iMessage is blue, SMS and RCS are green, and
  the message box says which way a conversation goes.

## 0.2.0 — 2026-11-19

- **One-time codes.** Codes in incoming messages are spotted and shown in
  the status bar; `Ctrl+Y` copies the latest one.
- **Search message text.** Press `/`, then `Ctrl+B` to download your
  history's text for word search. Enter on a result jumps to that message.
- **Prebuilt downloads.** `sh install.sh` installs Fizz without Rust, and
  `fizz update` keeps it current.
- **Replies, edits and unsends.** Select a message with `Tab`: `R` replies
  to it, `e` edits one of yours, `u` unsends it (these need the Private
  API helper).
- **Group conversations.** Capital `G` starts one; typing indicators show
  both ways.
- **Delete a conversation** with capital `D` in the chat list (it asks
  first).
- **Failed sends** can be tried again with `Ctrl+R`.
- **Stats.** `i` or `F2` shows latency, connection, CPU and memory, and
  details of the selected message.
- **Update banner.** Fizz says when a new version is out.

## 0.1.0 — 2026-11-19

- The first release: the chat list, conversations with pictures, sending
  text and files, tapbacks (`r` on a selected message), search with `/`,
  notifications, and colours that follow the Omarchy theme.
