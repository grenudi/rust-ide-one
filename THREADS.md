# Agents as threads in one Zed: the design

*For the author's review; nothing is built from it. Every line below is made from the rows of this repository's knowledge base by one named query (`tad q threads-doc`); to change the document, change the rows.*

**In short.** Today our agents work beside the author's editor: each is a desktop session that edits files on disk and, for Rust, asks a rust-analyzer of its own or one the broker shares. The proposal is to move the agents that write code - builders, programmers, keepers of a project's code - into the editor itself: each becomes a thread in the agent panel of one Zed, in the window of its project. All threads in a project and the author share that window's one rust-analyzer, so nothing loads twice and nothing starts cold between two short sessions; the author can watch any thread's edits as they happen. A project's window stays warm while the project is in focus - while a coordinator has work queued there or its lane holds the slot - and closes itself after an idle limit once nobody needs it. Coordinators, research and the Top stay desktop sessions: they start and message other sessions, which a thread cannot. Three pieces of Zed and its adapter are ours to make first, then the hold, the launcher and the start in ideal-agent, then one builder as a pilot while the author watches. The first step needs nothing built: try one Claude thread in stock Zed and see whether our start and guard reach it.

**The world before our case.** Editors used to have one user. Coding agents arrived as separate programs: a terminal or a desktop app runs the agent, which reads and writes the same files the editor shows, and each agent that wants to understand the code starts its own language server - the program that knows which name is which - beside the editor's. Zed changed one part of that: through the Agent Client Protocol (ACP) any agent can run inside Zed's agent panel as a thread, many threads at once, each seeing the editor's open buffers and showing its edits in the author's window. What Zed does not offer is for another program to start such a thread and let it work alone: its link for that fills in the prompt but, on purpose, never sends it.

**Our case.** Here, several agents work on the same projects on one lab machine, and their sessions are short. Each rust-analyzer on a large project holds about 2 GB and takes minutes to load; on 2026-12-03 at 14:13 the machine ran out of memory and the system killed the whole Claude app - every session at once. The broker now shares one rust-analyzer per project among sessions, under one memory budget. But the agents still work beside the author, not with him: he sees their edits only afterwards, in git. He wants one home for people and agents - the same IDE, the same language server, warm while the project is in focus.

*For example.* A workshop with one big lathe. Today every worker who comes in for an hour wheels in a lathe of their own, warms it up, uses it for ten minutes and wheels it out; the room fills up, and once it was so full the fire marshal sent everybody home. The proposal is one lathe per job, kept running while that job is on the board, used in turn by whoever is working on it - and the owner of the shop at his bench in the same room, seeing each piece as it is cut. When a job comes off the board, its lathe is switched off after a while; the foreman (the broker) decides which lathe goes first when the room is full.

## A warm Zed per project in focus

A project is in focus while someone holds it. A coordinator takes a hold for a project while its queue has work there or its lane holds the slot, and renews it as it goes; each hold has an end written on it. The author's own window counts as a hold that nobody else ends. The broker - the one program that already owns every shared rust-analyzer and the machine's memory budget - owns the holds and the warm windows: when no hold is live and no thread in the window is working, it waits the idle limit and closes the window; if memory is short, it closes the project idle longest first, never one where a thread is working. Zed's language servers count in that one budget, and the broker starts no second rust-analyzer for a project Zed already holds. The Zed process the broker starts runs outside the Claude app, so the system cannot kill it together with every session. Windows open behind the author's and never take his keyboard; each agent trusts only its own folder.

## How coordinators start agents as threads

A coordinator starts a builder much as now, with one command instead of a new desktop session: rust-ide-zed --thread with the role, the name, the brief and the project. It takes or renews the hold, opens the project's window if it is not open, starts a Claude thread there whose first message is the same four-line header a desktop session gets, and records the thread - who started it, its role, when - so that the coordinator, the lanes-waker and the patrol can list every thread and its state (working, waiting, stopped by an error). A thread cannot send messages to sessions: its report is what a report already is in substance - its change landed, its hand-over row, and a short report file in the starter's notes folder - and the starter sees it when the thread's state turns to waiting. After a usage limit, the coordinator sends the thread "continue". The slot hand-off between lanes is between coordinators and does not change. In ideal-agent, orchestrate-agents starts a builder as a thread where its project has a warm Zed; the start and the guard must reach a thread - whether they do by themselves is the first thing to try.

## What is lost or risky

What a thread will not have that a desktop session has: sending messages to and starting other sessions; the app's task list and wrap-up box, artifacts, the browser pane and scheduled tasks; the usage display; and possibly the plugin's hooks, skills and subagents, the permission modes and the session id our window ownership keys on - not known until tried. What is risky: threads do not appear in the app's linked-sessions list, so the coordinators and the author follow them through the launcher's listing and Zed's threads sidebar; many threads in one window can crowd the author's view, which Zed's sidebar groups by project and its notifications soften; the start verb is a door into a running editor, kept to the same user's local socket and never opened to links; and every Zed release must carry three topics of ours until upstream takes them.

## The things it makes, and what each answers

| | The warm workspace | The hold | The thread | The thread record |
|---|---|---|---|---|
| What are you? | a thing that runs: a project's window in the user's one Zed, with its language servers | a wish written down: keep this project warm until T | a thing that runs: one agent's ACP session in the panel | something observed: who started which thread, when, its state |
| Which one? | the project's root folder | project, holder session, until | its ACP session id | the session id |
| Who answers for you? | the broker | the coordinator that took it (the author for his own window) | its starter | the launcher's state, read from Zed's listing |
| How do I ask you? | rust-ide-broker --status | rust-ide-zed --hold, listed by --status | rust-ide-zed --threads (Zed's listing, topic 3) | rust-ide-zed --threads |
| Who ends you? | the broker, after the idle limit once no hold is live and no thread works, or for the budget | its until, or its holder when the queue is empty there | its starter, archiving it after the report | ends with the thread |
| Where from? | the first hold's launch | a coordinator's queue or slot | rust-ide-zed --thread with a brief | the launch, then Zed's state |
| Why? | one rust-analyzer per project, nothing cold (the author, 2026-12-03) | "in focus" written down with an end | agents work through his IDE | the waker, the patrol and the starter must see threads |
| Who may change you? | the broker only; the author's own window is never closed by it | its holder | its starter and the author | the launcher |
| How do we know? | not known yet: the pilot measures it | not known yet | not known yet: the first try | not known yet |

## The decision

**Builders and code agents run as ACP threads in one warm Zed per project in focus, held by coordinators, owned by the broker, started by a CLI verb of ours; coordinators stay desktop** (`2026-12-03-agents-as-threads-in-one-zed`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review; nothing is built from it.



1. WHO BECOMES A THREAD. Builders, programmers and keepers whose resource is a project's code run as ACP threads (claude-agent-acp) in the agent panel of one warm Zed, in the window of their project. The Top, coordinators, lane-coordinators, the orchestrator, research leads, the patrol, stewards and keepers of hardware stay desktop sessions: they start and message sessions, read widely, or touch devices, not code.



2. THE ORDER. (a) rhizoid's zed-integration-cutting (rust-ide-zed-rhizcut); (b) topic 1, the LSP proxy in Zed (rust-ide-zed-lsp-topic), and topic 2, the tool pair in the adapter (rust-ide-adapter-lsp-topic), together; (c) our agent_servers setting pinning that adapter; (d) topic 3 on grenudi/zed: a local start verb (ide-threads-zed-start-verb); (e) the warm holds (ide-threads-warm-holds); (f) the launcher (ide-threads-launch) and ideal-agent's start and report for threads (ide-threads-ideal-agent-start); (g) one rust-ide-one builder as a thread, with the author watching (ide-threads-pilot); then lane by lane. Before all of it, and needing none of it: ide-threads-adapter-loads-our-start, which settles the biggest unknown in an hour on stock Zed.



3. TOPIC 3, THE START VERB. Zed's CLI, through the socket a running Zed already listens on for its own CLI (a same-user local caller, not a link), gains: start an external-agent thread in a project's workspace with a first prompt read from a file and sent, printing the thread's ACP session id; list threads as JSON (session id, project, agent, state generating / waiting / stopped by error, started); and send a message to a thread by session id (a "continue" after a usage limit). The zed://agent?prompt= link stays as Zed made it, never sent unread.



4. THE WARM ZED. One Zed process per user - the author's own - with one workspace window per project in focus; each project's rust-analyzer is the one Zed starts there, shared by every thread in it and by him. "In focus" is a hold, a written wish with an end: a coordinator takes one for a project while its queue holds work there or its lane holds the slot (rust-ide-zed --hold PROJECT --by SESSION --until T, renewed as it goes); the author's own window is a hold nobody else ends. The broker owns every hold (it already owns the bridges and the machine's one memory budget): a project's window ends when no hold is live and no thread in it is generating, after the idle limit (20 minutes, as for bridges), closed through the desktop adapter; Zed's language servers count in the same budget, and a hold that does not fit ends the idle-longest warm project first, never one with a thread working. When Zed holds a project's rust-analyzer, the broker starts no bridge of its own for that project: one per project, whoever holds it. A Zed the broker starts runs in its own user scope, outside the Claude app's group, so one session's excess does not kill it and it is not counted as the app's. Windowed, behind his window, never taking focus, one folder trusted (the decisions on windows hold).



5. STARTING A THREAD. A coordinator runs rust-ide-zed --thread --role R --name N --brief FILE PROJECT: it takes or renews the hold, opens the workspace if needed and starts the thread with the same first prompt a desktop session gets (the Role / Name / Also / Brief header); it records the thread (session id, project, role, name, starter, when) in the launcher's state, which --threads prints for the coordinator, the waker and the patrol. A thread is its starter's: the starter archives it when its report has come and is read back from main.



6. REPORTS AND WAKING. A thread cannot message a session. Its last act is the same as now in substance: its work landed, its hand-over row, and its report as a file in the starter's notes folder; its state becomes waiting. The starter learns of it from --threads at its pauses and from the lanes-waker, which reads --threads on its round. The slot hand-off is between coordinators and is unchanged.



7. USAGE LIMITS AND RECOVERY. A thread stopped by a limit stays in Zed's history; when the limit resets its coordinator sends it "continue" by the start verb's send. If Zed itself ended, its threads are loaded from history where the adapter can load a session (not known yet; question ide-threads-resume).



8. IN IDEAL-AGENT AND THE APP. orchestrate-agents: a builder for a project that has a warm Zed is started as its thread, otherwise as a desktop session as today. The start: under the adapter the plugin's hooks bring the card and the guard if the adapter loads them; if not, the launcher puts the start's output into the first prompt and the guard is the gap to close first. The app needs no change; threads do not appear in its linked-sessions note, so --threads is that view.



THE THINGS IT MAKES, each answering the questions (know-the-thing; detail in the document's table, plain row things): the warm workspace (runs; owner the broker; ends by idle after its last hold), the hold (intent; owner the coordinator that takes it; ends at its until or when its queue has nothing there), the thread (runs; owner its starter; ends archived by it), the thread record (evidence; owner the launcher's state; ends with the thread). Not known yet: the adapter's settings, hooks and resume; a warm project's memory with several threads.

*Why.* The author (2026-12-03): he agreed with the ACP route and with the Top's point that threads inside one Zed share its one rust-analyzer per project - lighter than bridges per session, and his "one home for humans and agents"; and: "those session of zed could stay up in the back while the project is in focus, so that it all doesnt have to coldstart between short builder, agent sessions". The memory kill of 14:13 CET (research rust-ide-memory-kill-and-broker) showed that what sessions start must be shared and owned. Zed already runs many threads per project with one language server, follow mode and a review pane (research ide-threads-looked-around); what is missing is a way to start a thread from outside, which Zed's own link refuses on purpose - so it is a topic of ours, as decision 2026-12-02-zed-through-our-rhizcut makes room for.

*Rejected.* Keeping every agent a desktop session on the broker's shared bridge (what is built): light enough, but the author does not see the work live and agents do not work through his IDE - not his intent. Our own headless ACP client serving the LSP proxy from the broker: shares the server without Zed but rebuilds an editor-side client and shows him nothing. Zed's remote server headless on localhost: not known whether external-agent threads run without a window, more moving parts for a window he wants anyway. A Zed per agent or per project (own data folder): a Zed and a rust-analyzer each, the memory the crash taught us to share, and no trust database before its first start (already rejected in 2026-12-03-a-runs-window-is-its-own). Starting threads through zed://agent?prompt=: Zed never sends such a prompt unread, on purpose; patching that guard off would open every link on the machine. Coordinators and the Top as threads too: they need to start and message sessions, which a thread cannot. Keeping the broker's bridge beside Zed's server for the same project: two rust-analyzers for one project.

</details>

**The composition declares Zed's Claude Agent (agent_servers.claude-acp, type registry) in settings/zed.json, so a launch that writes Zed's settings never drops it** (`2026-12-03-the-composition-declares-the-claude-agent`)

<details><summary>the decision, why, and what was rejected</summary>

settings/zed.json carries agent_servers: {claude-acp: {type: registry}}; the flake puts it in zed-settings.json and rust-ide-zed writes it with the rest. An agent or option the author wants kept across launches is declared there the same way.

*Why.* The author's thread broke on 2026-12-03 when a launch rewrote settings.json without the entry Zed had written (research ide-threads-claude-agent-dropped); the Top asked that the composition declare it as data so no launch breaks it.

*Rejected.* Letting the launcher merge Zed's own file with the composition's: two owners of one setting, and the composition no longer says what Zed runs with. Leaving it to the author to re-add after each launch: it breaks his threads silently. A custom agent_servers entry pointing at a pinned adapter path: the registry entry is what Zed itself writes and keeps current; a pin of our own adapter is topic 2's later step.

</details>

**The author approved the threads design; its three open questions take the design's proposals as defaults until he says otherwise; step 1, the trial, goes first** (`2026-12-03-threads-design-accepted-with-defaults`)

<details><summary>the decision, why, and what was rejected</summary>

ACCEPTED: decision 2026-12-03-agents-as-threads-in-one-zed is no longer only proposed; the author approved it. Its open questions take the design's proposals as defaults, each standing until he says otherwise: threads live in his own Zed and their windows never take his focus (question ide-threads-in-his-zed); a warm Zed's idle limit is 20 minutes (ide-threads-idle-limit); the roles that become threads are builders, programmers and code keepers (ide-threads-who-is-a-thread). Work begins with step 1 alone, the trial of one Claude thread in stock Zed (ide-threads-adapter-loads-our-start); no topic is built and no rhizoid cutting changed until its result is reported.

*Why.* The author, relayed by the Top 2026-12-03: "Approve, try it" (turn of today); the Top set the three defaults to the design's own proposals, to stand until he says otherwise.

</details>

## Open questions

### For the author to decide

- **rust-ide-zed rewrites Zed's settings at each launch, so a change you make inside Zed (a theme, a font, an agent) is lost at the next launch unless it is declared in the composition - should the launcher warn you of what it drops, or keep your own changes in a layer of their own?** Your word; either is a small launcher change for the builder. (`ide-threads-author-settings-lost`)

### For the build to measure first

- **Does claude-agent-acp load the user's settings, plugins and hooks (ideal-agent's start and guard), skills and subagents, and what permission modes and session id does a thread have?** One thread in stock Zed 1.30.2 in a throwaway folder (backlog ide-threads-adapter-loads-our-start). (`ide-threads-adapter-settings`)
- **What does a warm project hold in memory - Zed's window, its rust-analyzer and each thread's adapter and Claude process - with one, two and four threads?** The pilot, read by the broker's status (backlog ide-threads-pilot). (`ide-threads-memory`)
- **A thread appears in the desktop sessions' peer list: can a coordinator message a thread, and can a thread send its report back with SendMessage, instead of a report file?** Once a thread is signed in: one message each way between a throwaway thread and a throwaway desktop session. (`ide-threads-messaging`)
- **Can a thread be continued after a usage limit, and loaded again after Zed restarts?** In the same try: stop a thread, restart Zed, reopen it from history and send 'continue'. (`ide-threads-resume`)

### For research to read

- **Is there a lighter way than the waker's round for a desktop coordinator to learn that a thread finished - a command Zed runs when a thread stops?** Read Zed's notify_when_agent_waiting code path; if none, a hook in topic 3. (`ide-threads-waking`)

## The work, in order

First, needing nothing built: one Claude thread in stock Zed, to see what of our start, guard, skills and resume reach it. Then rhizoid's Zed cutting; then the LSP proxy in Zed and the tool pair in the adapter, together; then our start verb as a third Zed topic, and, beside it, the broker's warm holds; then the launcher and ideal-agent's start for threads; then one rust-ide-one builder as a thread while the author watches. Lane by lane after that.

1. **ide-threads-adapter-loads-our-start** - Settle first: does a Claude thread in stock Zed 1.30.2 (claude-agent-acp) load the user's settings, the ideal-agent plugin's start and guard, skills and subagents, and which permission modes and session id it has
   *Proof:* not written: a recorded try where the thread shows ideal-agent's start, the guard refuses a push to main, a skill and a subagent run; each observed, with the day
2. **ide-threads-warm-holds** - The broker owns warm holds: rust-ide-zed --hold PROJECT --by SESSION --until T keeps a project's window in the user's one Zed; the window ends after the idle limit once no hold is live and no thread works; Zed's servers count in the one budget
   *Proof:* not written: two holds under a small budget - the idle-longest project's window closed through the desktop adapter, never one with a thread generating; the Zed process outside the Claude app's group; rust-ide-broker --status shows each warm project's memory
3. **ide-threads-ideal-agent-start** - In ideal-agent: orchestrate-agents starts a builder as its project's thread where a warm Zed exists; the start and the guard reach a thread; a thread's report is a file in the starter's notes folder and its rows
   *Proof:* not written: ideal-agent's own test that a thread's first prompt carries the card and practices, and the guard refuses in a thread
   *Waits on:* ide-threads-adapter-loads-our-start
4. **ide-threads-zed-start-verb** - Topic 3 on grenudi/zed: Zed's CLI starts an external-agent thread in a project's workspace with a first prompt sent, lists threads as JSON with their state, and sends a message to a thread by session id
   *Proof:* not written: a test in Zed's tree that the verb starts a thread in the named workspace, its first prompt is sent, the session id printed, the listing shows it generating then waiting
   *Waits on:* rust-ide-zed-rhizcut
5. **ide-threads-launch** - rust-ide-zed --thread --role R --name N --brief FILE PROJECT starts an agent as a thread of the project's warm Zed with the launch header as its first prompt, records it, and --threads lists every thread with its starter and state
   *Proof:* not written: a launch records the thread and --threads shows it generating, then waiting after its report file is written
   *Waits on:* ide-threads-zed-start-verb,ide-threads-warm-holds,rust-ide-adapter-lsp-topic
6. **ide-threads-pilot** - Pilot: one rust-ide-one builder runs as a thread of rust-ide-one's warm Zed, lands its change, and its report reaches the starter, while the author watches it live
   *Proof:* not written: the builder's PR landed, its report read by its starter, one rust-analyzer for the project counted by the broker, the author saw the edits in his window
   *Waits on:* ide-threads-launch,ide-threads-ideal-agent-start

## The author's words

- 2026-12-03T14:30:19+01:00: (relayed by the Top, not verbatim) He agreed with the ACP route, and with the Top's point that agents as threads inside one Zed share Zed's single rust-analyzer per project, which is lighter than per-session bridges and is his "one home for humans and agents".
- 2026-12-03T14:30:20+01:00: did it makes sense to be qued after changes from consultation party land and come into power ?
- 2026-12-03T14:30:21+01:00: yes and those session of zed could stay up in the back while the project is in focus, so that it all doesnt have to coldstart between short builder, agent sessions
- 2026-12-03T16:01:42+01:00: Approve, try it

*Research behind it: `ide-threads-adapter-trial`, `ide-threads-claude-agent-dropped`, `ide-threads-looked-around`, `ide-threads-thread-login-and-peers` (`tad q row --id ID`).*

