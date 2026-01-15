---
name: fgp-imessage
description: Fast iMessage gateway for macOS via FGP daemon. 292x faster than MCP stdio.
version: 1.0.0
---

# FGP iMessage Gateway

Fast iMessage operations via FGP daemon (Unix socket) or CLI.

## EXECUTE IMMEDIATELY

**ARGUMENTS:** {{ARGUMENTS}}

When arguments are provided, execute via Bash NOW. Add `--json` for data commands:

```bash
fgp-imessage {{ARGUMENTS}}
```

If no arguments, show Reference below.

## Command Mapping

### Messaging & Reading

| User says | Execute |
|-----------|---------|
| `recent <N>` | `fgp-imessage recent --limit <N> --json` |
| `find <contact> [for "<query>"]` | `fgp-imessage find "<contact>" [--query "<query>"] --json` |
| `messages <name>` | `fgp-imessage messages "<name>" --limit 20 --json` |
| `unread` | `fgp-imessage unread --json` |
| `send <name> <message>` | `fgp-imessage send "<name>" "<message>"` |

### Analytics & Discovery

| User says | Execute |
|-----------|---------|
| `analytics [<contact>]` | `fgp-imessage analytics ["<contact>"] --json` |
| `followup` | `fgp-imessage followup --json` |
| `contacts` | `fgp-imessage contacts --json` |
| `unknown` | `fgp-imessage unknown --json` |

### Daemon Methods (via socket)

For daemon mode, use the client:

```bash
fgp-imessage-client recent --params '{"limit":20}'
fgp-imessage-client unread
fgp-imessage-client analytics --params '{"days":30}'
fgp-imessage-client bundle --params '{"include":"unread_count,recent,analytics"}'
```

## Reference

### Performance (FGP Daemon)

| Operation | FGP Daemon | MCP Stdio | Speedup |
|-----------|------------|-----------|---------|
| Recent messages | 8ms | 2,300ms | **292x** |
| Unread messages | 10ms | 2,300ms | **230x** |
| Analytics | 5ms | 2,400ms | **480x** |
| Bundle query | 15ms | N/A | Batched |

### Daemon Methods (8)

- `recent` - Get recent messages
- `unread` - Get unread messages
- `analytics` - Messaging statistics
- `followup` - Items needing follow-up
- `handles` - List active handles
- `unknown` - Unknown senders
- `discover` - Discover potential contacts
- `bundle` - Multi-query dashboard

### CLI Commands (27)

**Messaging**: send, send-by-phone, add-contact
**Reading**: messages, find, recent, unread, text-search, bundle, handles, unknown, attachments, voice, links, thread, scheduled, summary
**Groups**: groups, group-messages
**Analytics**: analytics, followup, reactions
**Contacts**: contacts
**RAG**: index, search, ask, stats, sources, clear

### Daemon Management

```bash
# Start daemon (background)
fgp-imessage-daemon start

# Start foreground (debug)
fgp-imessage-daemon start --foreground

# Check status
fgp-imessage-daemon status

# Stop daemon
fgp-imessage-daemon stop
```

### Socket Location

`~/.fgp/services/imessage/daemon.sock`

### Requirements

- macOS with Messages.app
- Full Disk Access for Terminal (read chat.db)
- Automation permission (AppleScript sending)
- Contacts synced to `config/contacts.json`
