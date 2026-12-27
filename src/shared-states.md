# The shared server: its states, and who may change them

One rust-analyzer answers for all worktrees of a repository ([shared.rs](shared.rs), [tools.rs](tools.rs),
[lsp.rs](lsp.rs)). This page says every state it and a worktree can be in, and who moves them. Read it before the code;
where the two differ, one of them is wrong.

## The one rule

**Which worktrees the server holds changes only while nobody asks, and nobody asks until it is settled again.**

One lock keeps it (`Shared::running`). Who asks holds it for reading, together with the others who ask. Who changes what
is held has it alone. A change goes over into its own question without letting go of the lock, so a worktree that has just
joined cannot leave before it is answered.

The server starts in no folder, and so holds what it is told of and nothing else (`NOWHERE`): rust-analyzer would load the workspace
of its folder by itself.

## The server

| State | Means | Ends when |
|---|---|---|
| none | no process | a worktree is asked about: it starts |
| unsettled | it runs, and what it holds changed since it last read and sorted everything | `Running::read` has seen it do both: settled. A worktree does not load: the culprit goes (below) |
| settled | it may be asked | a worktree joins, leaves or changes a manifest: unsettled. The last one leaves: none |
| dead | killed, crashed, or gave no answer in time (`Server::is_over`). What it held is held no more | the next asker drops it with its lists and starts another: unsettled. Who was being answered is told "not ready"; who had not asked yet tries once more |
| ended | the broker let go of it for good (`Shared::end`) | never: every asker is told "not ready" |

## A worktree

| State | Means | Moved by |
|---|---|---|
| away | the server does not hold it. If it was here before, `left` keeps what the server still knows of its files. None of them, nor of a crate outside the repository that only it builds with, is in another's answer | its first question: waiting |
| waiting | its files are read, and it stands in `waiting` | whoever has the lock next, itself or another, brings everybody who waits in one change: held |
| held | the server holds it. It is asked about only in a settled server | gone from disk; unasked for ten minutes; unasked longest of too many, for five; its manifest unreadable to cargo: away |
| given up | the server cannot load it though cargo can | its files change, or five minutes pass: away |

Joining, loading and leaving are no states of a worktree anybody can meet: they happen inside one change, while the lock is
held alone. "Asked" is the lock held for reading.

## Who may change what

| Who | Changes | Holds the lock |
|---|---|---|
| `settle`, for an asker whose worktree is not held, has a changed manifest, or finds the server unsettled | who is held; settled | alone |
| `leave`, for an asker whose manifest cargo cannot read | takes out that one worktree | alone |
| `leave_unused`, the broker's housekeeping | takes out the gone and the unused; ends the server with the last. It waits one second for the lock, else until next time | alone |
| `as_it_is`, for every other asker | only the text of its own worktree's changed files. Two askers in one worktree tell them in turn | for reading |
| `end` | kills the process; needs no lock, so it waits for nobody | none |

When a worktree does not load, `settle` tries three things in turn: those cargo cannot read leave; a new server starts with
the asker alone, and the others join again when they are asked about; the asker is given up. A change that fails
halfway ends the server, since nobody would know what it holds.

## Three things the lock alone does not settle

- **A compiler's check** takes too long to hold everybody still, so the lock is let go for it. rust-analyzer forgets every
  worktree's findings when it reads its workspaces anew, and counts that (`Server::unsettled`). Findings count only when it
  is the same server and that count did not move from the check's start until they were read, again under the lock. Else, and
  when the server ended during the check, it runs again, and when the time is over the answer says NOT COMPLETE. One
  check runs at a time (`Server::checking`), since the server does not say whose check began or ended.
- **A rename** is asked under the lock and written to disk before it is let go. Every place is compared with the file as it
  is, and all new texts are made, before the first is written.
- **A new or deleted file** of one worktree has rust-analyzer read its workspaces anew while others ask. What is held stays
  the same. An answer from in between is dropped and asked for again (`Server::ask_settled`).

## Whose a file is

A place is in the asker's answer when it is in its own worktree, or in a crate it builds with, wherever that is; its manifests
and cargo say which those are (`crates_beside`), and paths are compared by where they are on disk. It is left out when it is in another worktree, or in a
crate only another builds with. When cargo cannot resolve the asker's workspace the list may not be whole; then no crate is left
out for being another's.

## What it costs

- While one worktree joins, everybody waits: 4 to 36 s. Those who wait to join come in together, so nobody waits for more
  than the change under way and one of its own.
- A slow question keeps others from joining, and one who waits to join lets no new question past it, until its
  tool call is answered; each question to the server may take two minutes.
- A turn is waited for at most 150 s; then the answer is "not ready", never "none".
