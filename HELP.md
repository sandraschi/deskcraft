# DeskCraft Help

## Get Started

DeskCraft turns support e-mail into tickets for a business of one to ten people. It reads mail
files, drafts replies as `.eml` files and **never sends anything**: you send from your own mail
client.

### First steps

1. **Start the window** (`deskcraft-app`, or `start.bat`) and press Load demo data to look
   around.
2. **Set your support address** in Settings (or `deskcraft config --address ...`); mail from it
   counts as your reply.
3. **Ingest mail**: choose a folder of `.eml` files or a maildir, press Dry run, then Ingest.
4. **Answer a ticket**: open it, write in Reply (or pick a macro), Create draft, send it from your
   mail client, then mark it as sent.
5. **Watch SLA at risk** and the board of New, Open, Pending and Solved.

## Functions

- **Ingest** `.eml` files and maildirs, with threading and duplicates skipped.
- **Tickets** with status, priority, assignee, tags, internal notes and history.
- **Replies** as `.eml` drafts with placeholders; mark as sent afterwards.
- **Macros**: reply text plus the status and tags they set.
- **SLA** in business hours (Mon-Fri 08:00-17:00, Austrian holidays excluded), with an at-risk
  warning.
- **Board** with swimlanes by priority.
- **Escalation** to TaskCraft and **unhappy-customer signals** to GainCraft.

## Usage (GUI, CLI & MCP)

### In the window

Views on the left (All unsolved, Unassigned, Urgent and high, SLA at risk, Pending, Recently
solved), the Board, Unhappy customers, Macros, Ingest mail and Settings. Ctrl+K opens every
command with a form; F5 reloads. The table "In the window" below maps each task to its place.

### CLI

```powershell
deskcraft ingest D:\Mail\Support --dry-run
deskcraft list
deskcraft reply D-12 --macro geloest
deskcraft sla
```

Add `--json` for machine-readable output; `deskcraft <command> --help` shows all options.

### MCP

`deskcraft mcp` serves every command as a tool (`desk_ingest`, `desk_ticket_update`,
`desk_reply_draft`, `desk_sla_status` and the rest; full list in `docs/TOOLS.md`). Agent actions
appear in the ticket history with the actor `agent`.

## Tips & Tricks

- Always run an ingest with Dry run first; a real ingest is safe to repeat.
- Ingest your Sent folder too: replies are recognised by Message-ID and not stored twice.
- Put the status and tags into a macro so one click answers and files the ticket.
- Use Pending for tickets waiting on the customer.
- Use an internal note for what only the team should read.

## Common Pitfalls & Safety

- **Nothing is sent by DeskCraft.** A draft is not an answer until you send it and mark it as sent.
- **Outlook drag-and-drop gives `.msg` files**, which DeskCraft cannot read; export `.eml`
  instead (see Getting mail in).
- **The SLA clock does not pause while a ticket is pending** (known gap).
- **Unhappy-customer signals are keyword based**, not sentiment analysis; check them before
  sending them to GainCraft.
- **A reply can become a new ticket** when the client dropped the thread headers; merge by hand.
- **The MCP server only reads folders** allowed with `--allow-path`.
- **Demo data only so far**: DeskCraft has not been run against a real support mailbox.

## Planned Extensions

From `docs/PRD.md` and `docs/TIERED_PLAN.md` (as of 2026-12-13):

- Sending through SMTP once credentials can come from the Windows Credential Manager (craft-biz
  secrets, not built).
- The full eight-menu bar and the five-dialog Help suite.
- Navigation that follows the fleet pattern, a glyph check, `--smoke` parity and a standalone
  NSIS installer.

## Other Crafts

- **TaskCraft** receives escalations (once per ticket); `taskcraft inbox-drain` turns them into
  issues.
- **GainCraft** receives unhappy-customer signals for account health (`signals --emit`).
- **SMBCraft** embeds DeskCraft as its support desk.

## Reference

The task guide that follows was the whole of this file before 2026-12-13 and is kept as it was.

# deskcraft help

Task-oriented guide. Every command below also exists as an MCP tool (see [docs/TOOLS.md](docs/TOOLS.md)); add `--json` to any command for machine-readable output. `deskcraft <command> --help` shows all options.

## In the window

| Task | Where in `deskcraft-app` |
|---|---|
| What needs an answer | Views: All unsolved, SLA at risk |
| Answer a ticket | Click it, write in Reply (or pick a macro), Create draft, send it from your mail client, then Mark as sent |
| Take, prioritise, tag | Ticket page, left column |
| Note for the team | Ticket page, Internal note |
| Hand to engineering | Ticket page, Escalate to taskcraft |
| Tell gaincraft about unhappy customers | Unhappy customers, Send to gaincraft |
| Move many tickets | Board: drag between New, Open, Pending, Solved |
| Read new mail | Ingest mail: choose the folder, Dry run, Ingest |
| Anything else | Ctrl+K: every command with a form |

Keys: Ctrl+K commands, Ctrl+mouse wheel or Ctrl +/- zoom, Ctrl+0 reset, F5 reload. Theme, language and zoom are kept in `ui.json` next to the database.

## First setup

```powershell
deskcraft config --address support@yourfirm.at --name "Yourfirm Support" --signature "Yourfirm Support`nWien"
```

The support address matters: mail **from** it is treated as your reply (it stops the first-response clock and is never turned into a ticket).

Ticket times and the SLA hours (Mon-Fri 08:00-17:00) use the desk's time zone, Europe/Vienna unless you set another: `deskcraft config --timezone Europe/London`. Set it before reading mail in: times already stored are not converted.

## Getting mail in

deskcraft reads files; it does not log into a mailbox.

- **Outlook:** dragging mails into Explorer produces `.msg` files, which deskcraft cannot read. Either add the same mailbox to Thunderbird and export from there, or use an Outlook add-in that saves `.eml`.
- **Thunderbird:** ImportExportTools NG > Export all messages in the folder > EML format.
- **Maildir** (from a Linux server or a sync tool): point at the folder that contains `cur/` and `new/`. On Windows, maildir file names use `!` instead of `:`.

```powershell
deskcraft ingest D:\Mail\Support --dry-run   # what would happen
deskcraft ingest D:\Mail\Support             # do it; safe to repeat
```

The result lists new tickets, messages appended to existing tickets, your own replies found, duplicates skipped and files that could not be parsed.

## Daily work

```powershell
deskcraft list                          # new, open, pending; urgent first
deskcraft list --status solved --text drucker
deskcraft show D-12                     # conversation, notes, history, SLA
deskcraft update D-12 --assignee "Anna" --priority high --tags drucker,hardware
deskcraft update D-12 --note "called the customer, toner ordered"
deskcraft update D-12 --status pending  # waiting for the customer
```

Status meanings: **new** (nobody answered), **open** (in progress), **pending** (waiting for the customer), **solved** (answered, may still reopen), **closed** (final; a later mail starts a new ticket).

## Replying

```powershell
deskcraft reply D-12 --body "Hallo {{first_name}}, ..."
deskcraft reply D-12 --macro geloest
```

This writes `outbox\D-12-....eml`. Open it with your mail client (double-click in Explorer opens Outlook or Thunderbird), check it, send it. Then tell deskcraft:

```powershell
deskcraft show D-12          # note the message number (#41 DRAFT)
deskcraft sent 41
```

If you later ingest your Sent folder, deskcraft recognises the reply by its Message-ID and does not store it twice.

Placeholders in bodies and macros: `{{name}}`, `{{first_name}}`, `{{ticket}}`, `{{subject}}`, `{{agent}}`.

## Macros

```powershell
deskcraft macro set geloest "Hallo {{first_name}}, das Problem ist behoben." --status solved --tags solved-macro
deskcraft macro list
```

A macro's status and tags are applied when the draft is written.

## SLA

```powershell
deskcraft sla
deskcraft sla --as-of "2026-11-09 12:00"
```

Business hours Mon-Fri 08:00-17:00, Austrian public holidays excluded. Targets:

| Priority | First response | Resolution |
|---|---|---|
| urgent | 1 h | 8 h |
| high | 4 h | 16 h |
| normal | 8 h | 40 h |
| low | 16 h | 80 h |

`at_risk` means 75 % of the target is used. The clock does not pause while a ticket is pending (known gap).

## Handing off

```powershell
deskcraft escalate D-12 --project OPS --details "reproducible on Chrome"
deskcraft signals            # who is unhappy
deskcraft signals --emit     # tell gaincraft (account health)
```

Escalation goes to taskcraft once per ticket (`taskcraft inbox-drain` turns it into an issue). Signals are keyword based and say so; they are not sentiment AI.

## Troubleshooting

- **"set the support address first"**: run `deskcraft config --address ...`.
- **A reply became a new ticket**: the client dropped In-Reply-To and changed the subject. Merge by hand: add a note and close the duplicate.
- **"file access disabled" in MCP**: start the server with `--allow-path <mail folder>`.
- **Umlauts look wrong in a draft**: the draft is UTF-8; old Outlook versions may need "Encoding > Unicode (UTF-8)" when opening it.
