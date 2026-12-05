import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Config.js" as Config

// Fizz in the bar: an unread count, and a panel with the recent
// conversations and a reply box. Everything shown comes from Service.qml,
// which runs `fizz bridge`; this file only draws it and passes on requests.
//
// Replies only, on purpose. Starting a conversation means choosing who it
// goes to, which belongs in the full app, so the panel has a button for that.
Panel {
  id: root
  moduleName: "eehkay.fizz"
  ipcTarget: "eehkay.fizz"

  // One service per shell. A shell without shared services gets a local one.
  readonly property var sharedService: bar && bar.shell && typeof bar.shell.serviceFor === "function"
    ? bar.shell.serviceFor(moduleName) : null
  readonly property var service: sharedService || localService
  Service {
    id: localService
    active: root.sharedService === null
  }
  function configure() { if (service) service.configure(settings) }
  onServiceChanged: configure()
  onSettingsChanged: configure()
  Component.onCompleted: configure()

  readonly property var st: service ? service.state : null
  readonly property var chats: st && st.chats ? st.chats : []
  readonly property int unread: st ? (Number(st.unread) || 0) : 0
  readonly property bool demo: setting("demo", false) === true
  readonly property bool showCount: setting("showCount", true) !== false
  readonly property bool stopped: !service || !service.running
  readonly property bool offline: !stopped && st && st.online === false
  readonly property string trouble: stopped ? ((service && service.problem) || "Fizz is not running")
    : (st && st.error && chats.length === 0 ? "Can't reach the server: " + st.error : "")

  // "list", or "chat" with the conversation being shown.
  property string view: "list"
  property string chatId: ""
  property int cursor: -1
  // The folder whose conversations the list is showing, by its row's id.
  // Once it empties it has no row, and the list is the main one again.
  property string folderId: ""
  readonly property var folder: {
    if (folderId === "") return null
    for (var i = 0; i < chats.length; i++) if (chats[i].id === folderId && chats[i].folder) return chats[i]
    return null
  }
  // What the list shows: the main list, or what is in the open folder.
  readonly property var rows: folder ? (folder.folder.chats || []) : chats
  readonly property var chat: {
    for (var i = 0; i < chats.length; i++) {
      if (chats[i].id === chatId) return chats[i]
      var inside = chats[i].folder ? chats[i].folder.chats || [] : []
      for (var j = 0; j < inside.length; j++) if (inside[j].id === chatId) return inside[j]
    }
    return null
  }
  // The service is shared between monitors, so only believe the open
  // conversation when it is the one this panel asked for.
  readonly property var convo: view === "chat" && st && st.open && st.open.id === chatId ? st.open : null
  readonly property string chatTitle: convo ? convo.title : (chat ? chat.title : "")
  readonly property var messages: convo && convo.messages ? convo.messages : []

  readonly property color ink: Commons.Color.popups.text
  readonly property color accent: Commons.Color.accent
  readonly property color urgentColor: bar ? bar.urgent : Commons.Color.urgent

  function showChat(id) {
    if (!service || !id) return
    picking = false
    chatId = id
    view = "chat"
    service.openChat(id)
    Qt.callLater(function() {
      var c = panel.loadedContent
      if (c && c.reply) { c.reply.text = ""; c.reply.forceActiveFocus() }
    })
  }

  function showList() {
    if (service && view === "chat") service.closeChat()
    picking = false
    var from = chatId
    view = "list"
    chatId = ""
    // Back onto the conversation just left, when it is still listed here.
    cursor = -1
    for (var i = 0; i < rows.length; i++) if (rows[i].id === from) cursor = i
    Qt.callLater(function() { if (panel.loadedContent) panel.loadedContent.forceActiveFocus() })
  }

  // A row: a folder's opens the folder, anything else the conversation.
  function choose(row) {
    if (!row) return
    if (row.folder) {
      folderId = row.id
      cursor = rows.length > 0 ? 0 : -1
    } else {
      showChat(row.id)
    }
  }

  // Out of the folder, back onto its row in the main list.
  function leaveFolder() {
    var from = folderId
    folderId = ""
    cursor = -1
    for (var i = 0; i < chats.length; i++) if (chats[i].id === from) cursor = i
  }

  // Esc: out of the emoji picker, the conversation, the folder, then closed.
  function back() {
    if (picking) closePicker()
    else if (view === "chat") showList()
    else if (folder) leaveFolder()
    else close()
  }

  function moveCursor(dy) {
    if (view !== "list" || rows.length === 0) return
    cursor = Math.max(0, Math.min(rows.length - 1, cursor + dy))
  }

  function activate() {
    if (view === "list" && cursor >= 0 && cursor < rows.length) choose(rows[cursor])
  }

  function folderSummary(row) {
    var f = row.folder || {}
    var count = Number(f.count) || 0
    var unread = Number(f.unread) || 0
    return count + (count === 1 ? " conversation" : " conversations") + (unread > 0 ? " · " + unread + " unread" : "")
  }

  // ---------- Emoji ----------
  // What the picker shows before anything is typed: the ones people send
  // most, behind any picked since the shell started. Typing searches the
  // shell's own emoji list, or these when there is none.
  readonly property var favourites: [
    { e: "😂", k: "joy laugh tears lol" }, { e: "❤️", k: "red heart love" },
    { e: "👍", k: "thumbs up yes ok like" }, { e: "😊", k: "smile blush happy" },
    { e: "😍", k: "heart eyes love" }, { e: "🙏", k: "pray please thanks" },
    { e: "😭", k: "sob cry" }, { e: "🥰", k: "smiling hearts love" },
    { e: "😅", k: "sweat smile phew" }, { e: "🤣", k: "rofl laugh rolling" },
    { e: "😘", k: "kiss blow" }, { e: "😉", k: "wink" },
    { e: "😎", k: "cool sunglasses" }, { e: "🤔", k: "thinking hmm" },
    { e: "🙄", k: "eye roll" }, { e: "😬", k: "grimace yikes awkward" },
    { e: "😢", k: "cry sad tear" }, { e: "😮", k: "wow surprised open mouth" },
    { e: "😡", k: "angry mad" }, { e: "😴", k: "sleep tired zzz" },
    { e: "👏", k: "clap applause" }, { e: "🙌", k: "raised hands yay hooray" },
    { e: "💪", k: "strong muscle flex" }, { e: "👀", k: "eyes look" },
    { e: "🔥", k: "fire lit hot" }, { e: "✨", k: "sparkles" },
    { e: "🎉", k: "party tada celebrate congrats" }, { e: "🥳", k: "party face celebrate birthday" },
    { e: "💯", k: "hundred perfect" }, { e: "✅", k: "check done yes" },
    { e: "👌", k: "ok perfect" }, { e: "🤞", k: "fingers crossed luck" },
    { e: "🤷", k: "shrug dunno" }, { e: "🤦", k: "facepalm" },
    { e: "👋", k: "wave hi hello bye" }, { e: "💀", k: "skull dead lol" }
  ]
  property var allEmojis: []
  property var recentEmojis: []
  property bool picking: false
  property string emojiQuery: ""
  property int emojiCursor: 0
  readonly property var emojiResults: {
    var q = emojiQuery.trim().toLowerCase()
    var out = []
    var seen = {}
    function add(item) { if (item && item.e && !seen[item.e]) { seen[item.e] = true; out.push(item) } }
    if (q === "") {
      for (var i = 0; i < recentEmojis.length; i++) add({ e: recentEmojis[i], k: "" })
      for (var j = 0; j < favourites.length; j++) add(favourites[j])
      return out
    }
    var from = allEmojis.length > 0 ? allEmojis : favourites
    for (var n = 0; n < from.length && out.length < 120; n++)
      if (String(from[n].k || "").toLowerCase().indexOf(q) >= 0) add(from[n])
    return out
  }

  FileView {
    path: (Quickshell.env("OMARCHY_PATH") || "/usr/share/omarchy") + "/shell/plugins/emojis/emojis.json"
    printErrors: false
    onLoaded: {
      try {
        var list = JSON.parse(text())
        if (Array.isArray(list)) root.allEmojis = list
      } catch (e) {}
    }
  }

  function openPicker() {
    picking = true
    emojiQuery = ""
    emojiCursor = 0
    Qt.callLater(function() {
      var c = panel.loadedContent
      if (c && c.emojiSearch) { c.emojiSearch.text = ""; c.emojiSearch.forceActiveFocus() }
    })
  }

  function closePicker() {
    picking = false
    Qt.callLater(function() {
      var c = panel.loadedContent
      if (c && c.reply && root.view === "chat") c.reply.forceActiveFocus()
    })
  }

  function togglePicker() { if (picking) closePicker(); else openPicker() }

  // Into the reply where the cursor was. A click leaves the picker open for
  // another; Enter in the picker's search puts it away.
  function pickEmoji(e, done) {
    var c = panel.loadedContent
    if (!c || !c.reply || !e) return
    var at = c.reply.cursorPosition
    c.reply.insert(at, e)
    c.reply.cursorPosition = at + e.length
    var r = [e]
    for (var i = 0; i < recentEmojis.length && r.length < 8; i++) if (recentEmojis[i] !== e) r.push(recentEmojis[i])
    recentEmojis = r
    if (done) closePicker()
  }

  function moveEmojiCursor(step) {
    if (emojiResults.length === 0) return
    emojiCursor = Math.max(0, Math.min(emojiResults.length - 1, emojiCursor + step))
  }

  function sendReply() {
    var c = panel.loadedContent
    if (!c || !c.reply || !service || chatId === "") return
    var text = c.reply.text.trim()
    if (text === "") return
    service.sendText(chatId, text)
    c.reply.text = ""
  }

  function launchFizz() {
    if (!bar) return
    close()
    bar.run("omarchy-launch-or-focus-tui --app-id=org.omarchy.fizz " + Util.shellQuote(Config.fizz) + (demo ? " --demo" : ""))
  }

  function sameDay(a, b) {
    return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate()
  }

  function clock(d) { return d.toLocaleTimeString(Qt.locale(), Locale.ShortFormat) }

  // When a conversation last moved, as briefly as a list row can say it.
  function when(ms) {
    if (!ms) return ""
    var d = new Date(Number(ms))
    var now = new Date()
    if (sameDay(d, now)) return clock(d)
    var yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1)
    if (sameDay(d, yesterday)) return "Yesterday"
    if (now.getTime() - d.getTime() < 6 * 86400000) return Qt.formatDate(d, "dddd")
    return Qt.formatDate(d, d.getFullYear() === now.getFullYear() ? "MMM d" : "MMM d, yyyy")
  }

  // A fuller one, for between messages.
  function stamp(ms) {
    var d = new Date(Number(ms))
    var day = when(ms)
    return sameDay(d, new Date()) ? day : day + " · " + clock(d)
  }

  function bubbleText(m) {
    var parts = []
    var files = m.attachments || []
    for (var i = 0; i < files.length; i++) parts.push("[" + files[i] + "]")
    if (m.text) parts.push(m.text)
    return parts.join("\n")
  }

  function tooltip() {
    if (trouble !== "") return "Fizz: " + trouble
    if (offline) return "Fizz: offline"
    if (unread === 0) return "Fizz: nothing unread"
    return "Fizz: " + unread + (unread === 1 ? " unread conversation" : " unread conversations")
  }

  onOpenedChanged: {
    if (opened) {
      cursor = -1
      view = "list"
      chatId = ""
      folderId = ""
      Qt.callLater(function() { if (panel.loadedContent) panel.loadedContent.forceActiveFocus() })
    } else {
      // Nothing is on screen any more, so nothing new should count as read.
      if (service && view === "chat") service.closeChat()
      picking = false
      view = "list"
      chatId = ""
    }
  }

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: "󰍡"
    labelText: root.showCount && root.unread > 0 && !vertical ? String(root.unread) : ""
    slotSize: Style.bar.iconSlot + (labelText !== "" ? Style.space(6 + 7 * labelText.length) : 0)
    active: root.unread > 0
    activeColor: root.accent
    dimmed: root.stopped || root.offline
    tooltipText: root.tooltip()
    onPressed: function(b) {
      if (b === Qt.RightButton) root.launchFizz()
      else root.toggle()
    }
  }

  KeyboardPanel {
    id: panel
    anchorItem: button
    owner: root
    bar: root.bar
    open: root.opened
    focusTarget: panel.loadedContent
    contentWidth: panel.fittedContentWidth(Style.space(360))
    contentHeight: panel.fittedContentHeight(panel.loadedContentHeight)

    content: PanelKeyCatcher {
      id: keys
      property alias reply: reply
      property alias emojiSearch: emojiSearch
      anchors.fill: parent
      implicitHeight: column.implicitHeight
      // While a reply or an emoji search is being typed, every key is the field's.
      blocked: reply.activeFocus || emojiSearch.activeFocus
      onMoveRequested: function(dx, dy) {
        if (dy !== 0) root.moveCursor(dy)
        else if (dx < 0 && root.view === "list" && root.folder) root.leaveFolder()
        else if (dx > 0 && root.view === "list" && root.rows[root.cursor] && root.rows[root.cursor].folder) root.activate()
      }
      onActivateRequested: root.activate()
      onCloseRequested: root.back()
      onTabRequested: function(direction) { root.switchPanel(direction) }
      onTextKey: function(t) {
        if (root.view === "chat" && (t === "r" || t === "i")) reply.forceActiveFocus()
        else if (t === "o") root.launchFizz()
      }

      ColumnLayout {
        id: column
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        spacing: Style.spacing.md

        // ---------- Header ----------
        RowLayout {
          Layout.fillWidth: true
          spacing: Style.spacing.sm

          Button {
            visible: root.view === "chat" || root.folder !== null
            iconText: "󰅁"
            tooltipText: root.view === "chat" ? "Back (Esc)" : "Back to conversations (Esc)"
            onClicked: root.back()
          }
          Text {
            visible: root.view === "list" && root.folder === null
            textFormat: Text.PlainText
            text: "󰍡"
            color: root.unread > 0 ? root.accent : root.ink
            font.family: Style.font.family
            font.pixelSize: Style.font.icon
          }
          Text {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: root.view === "chat" ? root.chatTitle : (root.folder ? root.folder.title : "Messages")
            color: root.ink
            font.family: Style.font.family
            font.pixelSize: Style.font.title
            font.bold: true
            elide: Text.ElideRight
          }
          Text {
            textFormat: Text.PlainText
            visible: text !== ""
            text: root.demo ? "Demo" : (root.offline ? "Offline" : (root.view === "list" && root.unread > 0 ? root.unread + " unread" : ""))
            color: root.offline ? root.urgentColor : (root.demo ? root.accent : root.ink)
            opacity: root.offline || root.demo ? 1 : 0.6
            font.family: Style.font.family
            font.pixelSize: Style.font.bodySmall
          }
        }

        // ---------- Something is wrong ----------
        Text {
          Layout.fillWidth: true
          visible: root.trouble !== ""
          textFormat: Text.PlainText
          text: root.trouble
          color: root.urgentColor
          font.family: Style.font.family
          font.pixelSize: Style.font.bodySmall
          wrapMode: Text.Wrap
          maximumLineCount: 4
          elide: Text.ElideRight
        }

        // ---------- The conversations ----------
        Text {
          Layout.fillWidth: true
          visible: root.view === "list" && root.rows.length === 0 && root.trouble === ""
          textFormat: Text.PlainText
          text: root.st && root.st.loading ? "Loading…" : "No conversations yet"
          color: root.ink
          opacity: 0.6
          font.family: Style.font.family
          font.pixelSize: Style.font.bodySmall
        }

        ColumnLayout {
          Layout.fillWidth: true
          visible: root.view === "list" && root.rows.length > 0
          spacing: Style.spacing.xxs

          Repeater {
            model: root.view === "list" ? root.rows : []
            delegate: Item {
              id: chatRow
              required property var modelData
              required property int index
              readonly property bool current: root.cursor === index
              readonly property bool isFolder: !!modelData.folder
              // Unread and not muted: a muted conversation stays quiet.
              readonly property bool loud: modelData.unread === true && modelData.muted !== true
              Layout.fillWidth: true
              implicitHeight: rowBody.implicitHeight + Style.space(10)

              Rectangle {
                anchors.fill: parent
                radius: Style.cornerRadius
                color: root.ink
                opacity: chatRow.current ? 0.14 : (rowMouse.containsMouse ? 0.08 : 0)
              }
              RowLayout {
                id: rowBody
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.leftMargin: Style.space(6)
                anchors.rightMargin: Style.space(6)
                spacing: Style.spacing.md

                Rectangle {
                  Layout.alignment: Qt.AlignVCenter
                  width: Style.space(7)
                  height: width
                  radius: width / 2
                  color: chatRow.modelData.unread ? (chatRow.loud ? root.accent : root.ink) : "transparent"
                  opacity: chatRow.loud ? 1 : 0.4
                }
                ColumnLayout {
                  Layout.fillWidth: true
                  spacing: Style.spacing.xxs
                  RowLayout {
                    Layout.fillWidth: true
                    spacing: Style.spacing.sm
                    Text {
                      visible: chatRow.isFolder
                      textFormat: Text.PlainText
                      text: "󰉋"
                      color: chatRow.loud ? root.accent : root.ink
                      opacity: chatRow.loud ? 1 : 0.7
                      font.family: Style.font.family
                      font.pixelSize: Style.font.body
                    }
                    Text {
                      Layout.fillWidth: true
                      textFormat: Text.PlainText
                      text: chatRow.modelData.title || ""
                      color: root.ink
                      opacity: chatRow.modelData.muted === true ? 0.6 : 1
                      font.family: Style.font.family
                      font.pixelSize: Style.font.body
                      font.bold: chatRow.loud
                      elide: Text.ElideRight
                    }
                    Text {
                      visible: chatRow.modelData.muted === true
                      textFormat: Text.PlainText
                      text: "󰂛"
                      color: root.ink
                      opacity: 0.5
                      font.family: Style.font.family
                      font.pixelSize: Style.font.caption
                    }
                    Text {
                      visible: chatRow.modelData.pinned === true
                      textFormat: Text.PlainText
                      text: "󰐃"
                      color: root.ink
                      opacity: 0.5
                      font.family: Style.font.family
                      font.pixelSize: Style.font.caption
                    }
                    Text {
                      textFormat: Text.PlainText
                      text: root.when(chatRow.modelData.time)
                      color: chatRow.loud ? root.accent : root.ink
                      opacity: chatRow.loud ? 1 : 0.5
                      font.family: Style.font.family
                      font.pixelSize: Style.font.caption
                    }
                  }
                  Text {
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    text: chatRow.isFolder ? root.folderSummary(chatRow.modelData)
                      : (chatRow.modelData.from_me ? "You: " : "") + (chatRow.modelData.preview || "")
                    color: root.ink
                    opacity: chatRow.loud ? 0.9 : 0.6
                    font.family: Style.font.family
                    font.pixelSize: Style.font.bodySmall
                    elide: Text.ElideRight
                    maximumLineCount: 1
                  }
                }
              }
              MouseArea {
                id: rowMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.choose(chatRow.modelData)
              }
            }
          }
        }

        // ---------- One conversation ----------
        Text {
          Layout.fillWidth: true
          visible: root.view === "chat" && root.messages.length === 0
          textFormat: Text.PlainText
          text: root.convo && root.convo.error ? "Couldn't load this conversation: " + root.convo.error
            : (!root.convo || root.convo.loading ? "Loading…" : "No messages yet")
          color: root.convo && root.convo.error ? root.urgentColor : root.ink
          opacity: root.convo && root.convo.error ? 1 : 0.6
          font.family: Style.font.family
          font.pixelSize: Style.font.bodySmall
          wrapMode: Text.Wrap
        }

        Flickable {
          id: scroller
          Layout.fillWidth: true
          Layout.preferredHeight: Math.min(thread.implicitHeight, Style.space(340))
          visible: root.view === "chat" && root.messages.length > 0
          contentWidth: width
          contentHeight: thread.implicitHeight
          clip: true
          boundsBehavior: Flickable.StopAtBounds
          // Stay on the newest message as the conversation grows.
          function toEnd() { contentY = Math.max(0, contentHeight - height) }
          onContentHeightChanged: toEnd()
          onHeightChanged: toEnd()

          Column {
            id: thread
            width: scroller.width
            spacing: Style.spacing.sm

            Repeater {
              model: root.messages
              delegate: Column {
                id: entry
                required property var modelData
                required property int index
                readonly property var before: index > 0 ? root.messages[index - 1] : null
                readonly property bool mine: modelData.from_me === true
                readonly property bool failed: !!modelData.failed
                // A time between messages more than half an hour apart.
                readonly property bool gap: !before || Number(modelData.time) - Number(before.time) > 30 * 60000
                readonly property bool named: root.convo && root.convo.group && !mine && !modelData.note
                  && modelData.sender !== "" && (gap || !before || before.from_me || before.note || before.sender !== modelData.sender)
                width: thread.width
                spacing: Style.spacing.xxs

                Text {
                  visible: entry.gap
                  width: parent.width
                  horizontalAlignment: Text.AlignHCenter
                  textFormat: Text.PlainText
                  text: root.stamp(entry.modelData.time)
                  color: root.ink
                  opacity: 0.45
                  font.family: Style.font.family
                  font.pixelSize: Style.font.caption
                }
                Text {
                  visible: entry.modelData.note === true
                  width: parent.width
                  horizontalAlignment: Text.AlignHCenter
                  textFormat: Text.PlainText
                  text: entry.modelData.text || ""
                  color: root.ink
                  opacity: 0.55
                  font.family: Style.font.family
                  font.pixelSize: Style.font.caption
                  font.italic: true
                  wrapMode: Text.Wrap
                }
                Text {
                  visible: entry.named
                  textFormat: Text.PlainText
                  text: entry.modelData.sender || ""
                  color: root.accent
                  font.family: Style.font.family
                  font.pixelSize: Style.font.caption
                  leftPadding: Style.space(4)
                }
                Rectangle {
                  id: bubble
                  visible: entry.modelData.note !== true
                  anchors.right: entry.mine ? parent.right : undefined
                  anchors.left: entry.mine ? undefined : parent.left
                  width: Math.min(said.implicitWidth, Math.round(thread.width * 0.82))
                  height: said.height
                  radius: Style.cornerRadius > 0 ? Style.cornerRadius : Style.space(3)
                  color: entry.failed ? Util.alpha(root.urgentColor, 0.18)
                    : (entry.mine ? Util.alpha(root.accent, 0.24) : Util.alpha(root.ink, 0.09))
                  border.width: entry.failed ? 1 : 0
                  border.color: root.urgentColor
                  opacity: entry.modelData.pending ? 0.55 : 1

                  Text {
                    id: said
                    width: Math.min(implicitWidth, Math.round(thread.width * 0.82))
                    textFormat: Text.PlainText
                    text: root.bubbleText(entry.modelData)
                    color: root.ink
                    font.family: Style.font.family
                    font.pixelSize: Style.font.body
                    wrapMode: Text.Wrap
                    padding: Style.space(6)
                    leftPadding: Style.space(9)
                    rightPadding: Style.space(9)
                  }
                  MouseArea {
                    anchors.fill: parent
                    enabled: entry.failed
                    cursorShape: entry.failed ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: if (root.service) root.service.retry(root.chatId, entry.modelData.id)
                  }
                }
                Text {
                  visible: text !== ""
                  anchors.right: entry.mine ? parent.right : undefined
                  anchors.left: entry.mine ? undefined : parent.left
                  textFormat: Text.PlainText
                  text: entry.failed ? "Not sent · click the message to try again"
                    : (entry.modelData.pending ? "Sending…" : (entry.modelData.reactions || []).join(" "))
                  color: entry.failed ? root.urgentColor : root.ink
                  opacity: entry.failed ? 1 : 0.7
                  font.family: Style.font.family
                  font.pixelSize: Style.font.caption
                  leftPadding: Style.space(4)
                  rightPadding: Style.space(4)
                }
              }
            }
          }
        }

        // ---------- Emoji picker ----------
        ColumnLayout {
          Layout.fillWidth: true
          visible: root.view === "chat" && root.picking
          spacing: Style.spacing.sm

          TextField {
            id: emojiSearch
            Layout.fillWidth: true
            foreground: root.ink
            placeholderText: "Search emoji"
            onTextChanged: { root.emojiQuery = text; root.emojiCursor = 0 }
            Keys.onPressed: function(event) {
              var cols = emojiGrid.columns
              if (event.key === Qt.Key_Escape) root.closePicker()
              else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                var hit = root.emojiResults[root.emojiCursor]
                if (hit) root.pickEmoji(hit.e, true)
              }
              else if (event.key === Qt.Key_Tab || event.key === Qt.Key_Backtab) root.closePicker()
              else if (event.key === Qt.Key_Down) root.moveEmojiCursor(cols)
              else if (event.key === Qt.Key_Up) root.moveEmojiCursor(-cols)
              else if (event.key === Qt.Key_Right && emojiSearch.cursorPosition === emojiSearch.length) root.moveEmojiCursor(1)
              else if (event.key === Qt.Key_Left && emojiSearch.cursorPosition === emojiSearch.length && root.emojiCursor > 0) root.moveEmojiCursor(-1)
              else return
              event.accepted = true
            }
          }

          GridView {
            id: emojiGrid
            readonly property int columns: Math.max(1, Math.floor(width / Style.space(36)))
            readonly property int rowCount: Math.ceil(root.emojiResults.length / columns)
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(rowCount, 4) * cellHeight
            visible: root.emojiResults.length > 0
            cellWidth: width / columns
            cellHeight: Style.space(36)
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: root.emojiResults
            currentIndex: root.emojiCursor
            onCurrentIndexChanged: positionViewAtIndex(currentIndex, GridView.Contain)
            delegate: Item {
              id: cell
              required property var modelData
              required property int index
              width: emojiGrid.cellWidth
              height: emojiGrid.cellHeight
              Rectangle {
                anchors.fill: parent
                anchors.margins: Style.space(2)
                radius: Style.cornerRadius
                color: root.ink
                opacity: cell.index === root.emojiCursor ? 0.14 : (cellMouse.containsMouse ? 0.08 : 0)
              }
              Text {
                anchors.centerIn: parent
                textFormat: Text.PlainText
                text: cell.modelData.e
                font.pixelSize: Math.round(Style.font.title * 1.4)
              }
              MouseArea {
                id: cellMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: { root.emojiCursor = cell.index; root.pickEmoji(cell.modelData.e, false) }
              }
            }
          }

          Text {
            Layout.fillWidth: true
            visible: root.emojiResults.length === 0
            textFormat: Text.PlainText
            text: "No emoji matches “" + root.emojiQuery.trim() + "”"
            color: root.ink
            opacity: 0.6
            font.family: Style.font.family
            font.pixelSize: Style.font.bodySmall
            elide: Text.ElideRight
          }
        }

        // ---------- Reply box ----------
        // Grows with what is typed, up to three lines, then scrolls.
        BorderSurface {
          id: replyBox
          readonly property bool focused: reply.activeFocus
          readonly property bool hot: replyHover.hovered
          readonly property real inset: Style.space(3)
          Layout.fillWidth: true
          Layout.preferredHeight: Math.max(replyScroll.height, emojiButton.implicitHeight) + inset * 2 + borderTop + borderBottom
          visible: root.view === "chat"
          enabled: !root.stopped
          radius: Style.cornerRadius
          color: Style.controlFill(focused, hot, root.ink, root.accent)
          borderSpec: Border.controlSpec(focused ? "focus" : (hot ? "hover-cursor" : "normal"), root.ink, root.accent)

          HoverHandler { id: replyHover }

          FontMetrics { id: replyFont; font: reply.font }

          Button {
            id: emojiButton
            anchors.left: parent.left
            anchors.bottom: parent.bottom
            anchors.leftMargin: replyBox.inset + replyBox.borderLeft
            anchors.bottomMargin: replyBox.inset + replyBox.borderBottom
            iconText: "󰇵"
            foreground: root.ink
            selected: root.picking
            horizontalPadding: Style.space(4)
            verticalPadding: Style.space(2)
            tooltipText: root.picking ? "Close emoji (Esc)" : "Emoji (Ctrl+E)"
            onClicked: root.togglePicker()
          }

          Flickable {
            id: replyScroll
            anchors.left: emojiButton.right
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.rightMargin: replyBox.inset + replyBox.borderRight
            height: Math.min(reply.implicitHeight, Math.ceil(replyFont.lineSpacing * 3) + reply.topPadding + reply.bottomPadding)
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            Controls.TextArea.flickable: Controls.TextArea {
              id: reply
              textFormat: TextEdit.PlainText
              wrapMode: TextEdit.Wrap
              background: null
              color: root.ink
              selectionColor: Style.selectionFillFor(root.ink, root.accent)
              selectedTextColor: root.ink
              placeholderText: root.chatTitle !== "" ? "Reply to " + root.chatTitle : "Reply"
              placeholderTextColor: Qt.darker(root.ink, 1.6)
              font.family: Style.font.family
              font.pixelSize: Style.font.body
              leftPadding: Style.space(4)
              rightPadding: Style.space(4)
              topPadding: Style.space(3)
              bottomPadding: Style.space(3)
              // Enter sends; Shift+Enter starts a new line.
              Keys.onReturnPressed: function(event) {
                if (event.modifiers & Qt.ShiftModifier) { event.accepted = false; return }
                root.sendReply()
              }
              Keys.onEnterPressed: function(event) {
                if (event.modifiers & Qt.ShiftModifier) { event.accepted = false; return }
                root.sendReply()
              }
              Keys.onEscapePressed: root.back()
              Keys.onPressed: function(event) {
                if (event.key === Qt.Key_E && (event.modifiers & Qt.ControlModifier)) {
                  root.togglePicker()
                  event.accepted = true
                }
              }
            }
          }
        }

        // ---------- Footer ----------
        PanelSeparator { Layout.fillWidth: true }

        RowLayout {
          Layout.fillWidth: true
          spacing: Style.spacing.sm
          Text {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            text: root.view === "chat" ? (root.picking ? "Enter picks · Esc back to typing" : "Enter sends · Shift+Enter new line · Ctrl+E emoji")
              : (root.folder ? "Esc goes back to all conversations" : "New conversations start in Fizz")
            color: root.ink
            opacity: 0.5
            font.family: Style.font.family
            font.pixelSize: Style.font.caption
            elide: Text.ElideRight
          }
          Button {
            text: "Open Fizz"
            bordered: true
            onClicked: root.launchFizz()
          }
        }
      }
    }
  }
}
