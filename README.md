<div align="center">

<img src="./assets/readme.png" alt="Headless Input" width="256">

# Alaydriem's Headless Input

[![Release](https://img.shields.io/github/v/release/alaydriem/amml-headless-input?include_prereleases)](https://github.com/alaydriem/amml-headless-input/releases)
[![Build](https://img.shields.io/github/actions/workflow/status/alaydriem/amml-headless-input/build.yml?branch=master&label=build)](https://github.com/alaydriem/amml-headless-input/actions/workflows/build.yml)
[![License](https://img.shields.io/github/license/alaydriem/amml-headless-input)](./LICENSE)
![Minecraft Bedrock](https://img.shields.io/badge/Minecraft_Bedrock-1.26.62-62B47A)
[![AMML](https://img.shields.io/badge/AMML-mod-4A90D9)](https://github.com/alaydriem/amml)

</div>

Drives the local player in Minecraft Bedrock with injected input. The input comes from tool calls, one at a time, or from an HCL control file that plays tick by tick. While a run is active, the mod manager blocks your keyboard and mouse. Real input comes back when the run ends.

Client-side only.

## Features

- Move, jump, sneak, sprint, turn, look at, attack, use, choose a hotbar slot and scroll
- Press any other key by name, such as `E` for the inventory or `Esc` to close a screen
- Walk to a point, walk into a portal, join a server, open a local world and leave a world
- Take a screenshot of the game and return it to the caller
- Control files with steps, repeats and timeouts, counted in game ticks
- The tools are on the AMML hub, which serves every game instance on the computer
- The run stops when you open the mod manager panel or the game stops ticking. A control-file run also stops when a screen opens during a step that moves the player or acts on the world (`move`, `jump`, `sneak`, `sprint`, `turn`, `look_at`, `attack`, `use`, `walk_to`, `walk_until_dimension`). A live session keeps running while a screen is open

## Installation

Install it with the [AMML launcher](https://github.com/alaydriem/amml/releases/latest). The launcher also installs the AMML loader and Alaydriem's Mod Manager, which this mod needs. Without the manager the mod cannot block input, so it stays off.

## Configuration

Settings are in the mod manager panel and saved to `mods/amml/@alaydriem/headless-input/config/config.hcl`.

| Setting | Default | Description |
| --- | --- | --- |
| `run.goal_timeout` | `"30s"` | The longest a goal step may run: `10s`, `30s`, `60s` or `120s` |
| `run.watchdog` | `"5s"` | The longest a run may go without a game tick: `2s`, `5s`, `10s` or `30s` |
| `live.idle` | `"30s"` | A live session ends after this long without a command: `10s`, `30s`, `60s` or `300s` |
| `files.folder` | `""` | The control-file folder. Empty is the mod data folder. To use another folder, set it in `config.hcl` |

## Using the tools

The tools are on the AMML hub at `http://127.0.0.1:28250/mcp`. The hub comes with Alaydriem's Mod Manager. On the hub, each tool name has the prefix `headless_`. For example, `status` is `headless_status`. Any program that can send MCP over HTTP can call the tools: an AI agent, a script, or a stream bot such as Streamer.bot. For the HTTP calls, see [Calling the tools from a program](#calling-the-tools-from-a-program).

Before a program can connect, turn on agent access in the AMML launcher: **Settings**, **Agents**, **Allow agents**. **Copy JSON** gives the hub address and an `Authorization: Bearer <secret>` header. Every request must send that header. Keep the secret private. **Rotate secret** makes a new secret. After that, every program needs the new secret.

With more than one game instance, pick one with the `instance` argument, or use `"*"` for all instances. The hub adds the `instance` argument to every tool. The hub tool `list_instances` lists the instances. With one instance, you can leave `instance` out.

### Live sessions and runs

You can drive the player in two ways:

- **Live session.** The first [action tool](#action-tools) starts a live session. Each later action tool adds to it. The session ends on `release`, on `stop`, or after `live.idle` (default 30 seconds) with no tool call.
- **Control-file run.** `run_control_file` starts a run. The run plays its steps, then ends by itself.

While a live session or a run is active, the mod manager blocks the player's keyboard and mouse. When it ends, the mod lets go of all held input and real input comes back. Only one of the two can be active. During a run, the action tools are refused. During a live session, `run_control_file` is refused.

In a live session, actions work together like this:

- Held keys add up. `move` with `forward`, then `move` with `left`, holds both keys.
- A key held without `for` stays down until the session ends. A key held with `for` comes up after that time.
- To let go of one key and keep the session, send the key again with `"for": "1t"`. To let go of all input, use `release`.
- A new `turn` or `look_at` replaces the turn that is in progress.
- A new `attack` or `use` lets go of the button that the last one holds, then starts.
- `press` taps wait in a queue. The mod taps one key on each two ticks. At most 8 taps can wait. When the queue is full, `press` is refused.
- An action tool returns when the game has the action. It does not wait for a hold or a turn to finish.

A live session keeps running while a screen (the inventory, chat) is open. A run fails when a screen opens during a step that moves the player. See [How a run ends](#how-a-run-ends).

### Replies and errors

Each tool returns one MCP tool result. The result holds a text block, and the text is JSON:

| Tool | Reply text |
| --- | --- |
| Action tools, `release`, `stop` | `{"ok":true}` |
| `run_control_file` | `{"run":7}`, the id of the run |
| `status` | See [status](#status) |
| `list_worlds` | A JSON array of the worlds |
| `screenshot` | A text block, then an image block. See [Screenshots](#screenshots) |

When a tool cannot do the action, the result has `"isError": true`, and the text block holds the reason. Some reasons:

| Reason | Cause |
| --- | --- |
| `a control file run is active` | An action tool was called during a run |
| `a live session is active` | `run_control_file` was called during a live session |
| `the last run is still ending` | The last run or session has not given input back yet. Try again |
| `no run or live session is active` | `stop` or `release` was called with nothing active |
| `too many presses are waiting; try again after the game ticks` | 8 `press` taps already wait |
| `several instances offer this tool, name one with "instance" ...` | More than one game is open. Set `instance` |
| `no instance offers this tool, or the instance is gone` | The game is not open, or the mod is off |

A bad argument, such as an unknown key or a bad duration, gives a reason that names the argument.

### Durations and angles

A duration is text. `"2s"` is 2 seconds. `"40t"` is 40 game ticks. The game runs at 20 ticks a second. Seconds can have decimals, such as `"0.5s"`. The shortest duration is 1 tick. The longest is one hour.

Yaw and pitch are in degrees:

| Yaw | The player faces |
| --- | --- |
| `0` | South (+Z) |
| `90` | West (−X) |
| `180` or `-180` | North (−Z) |
| `-90` | East (+X) |

A positive `turn` yaw turns the player to the right. A negative yaw turns to the left. Pitch `0` looks straight ahead, `90` looks straight down and `-90` looks straight up. The pitch stops at ±90. `look_at` turns the short way round.

### Action tools

These tools start or add to a live session.

| Tool | Arguments | Does |
| --- | --- | --- |
| `move` | `hold` (list of keys, required), `for` (duration, optional) | Holds keys. Keys: `forward`, `back`, `left`, `right`, `jump`, `sneak`, `sprint`. Without `for`, the keys stay down until the session ends |
| `jump` | `for` (optional) | Holds jump. Without `for`, until the session ends. For one jump, use `"for": "1t"` |
| `sneak` | `for` (optional) | Holds sneak. Without `for`, until the session ends |
| `sprint` | `for` (optional) | Holds sprint. Without `for`, until the session ends. Sprint moves the player only while `forward` is also held |
| `turn` | `yaw` (required), `pitch` (default 0), `over` (duration, required) | Turns by this many degrees over the time |
| `look_at` | `yaw` (required), `pitch` (default 0), `over` (duration, required) | Turns to face this yaw and pitch over the time |
| `attack` | `hold` (duration, optional) | Left mouse button: hits or mines. Without `hold`, one click. With `hold`, holds the button, for example to break a block |
| `use` | `hold` (duration, optional) | Right mouse button: places a block, uses or eats the held item. Without `hold`, one click. With `hold`, holds the button, for example to eat or draw a bow |
| `hotbar` | `slot` (1 to 9, required) | Selects a hotbar slot |
| `scroll` | `steps` (whole number, not 0, required) | Turns the mouse wheel this many notches. Positive scrolls up. In the world, this changes the hotbar slot |
| `press` | `key` (key name, required) | Taps one key: down on one tick, up on the next. See [Keys for press](#keys-for-press) |
| `join_server` | `address` (required), `port` (default 19132), `timeout` (optional) | Joins a server. It leaves the current world first |
| `join_world` | `world` (folder id or name, required), `timeout` (optional) | Opens a local world. It leaves the current world first. See [Local worlds](#local-worlds) |
| `leave_world` | `timeout` (optional) | Leaves the world for the main menu |

A `timeout` that is not given is `run.goal_timeout`.

### Keys for press

`press` takes a key name of the mod manager's key table. Case is ignored. `Esc` means `Escape`. A key with no name is `VK_0x01` to `VK_0xFF`, the Windows virtual-key code. The key does what the game binds to it. These are the default bindings:

| Key | Game action |
| --- | --- |
| `Q` | Drop the held item (one item) |
| `E` | Open the inventory. In a screen, close it |
| `Esc` | Close a screen. With no screen open, open the pause menu |
| `T` | Open chat |
| `F5` | Change the camera view |
| `F1` | Show or hide the HUD |
| `Enter` | Send chat, or confirm |

`press` refuses the keys that other tools hold: `W`, `A`, `S`, `D` (use `move`), `Space` (use `jump`), `Shift` (use `sneak`), `Ctrl` (use `sprint`) and `1` to `9` (use `hotbar`). Because `Ctrl` is refused, `press` cannot drop a whole stack.

### Other tools

| Tool | Arguments | Does |
| --- | --- | --- |
| `release` | none | Ends the live session. Lets go of all held input and gives input back |
| `stop` | none | Ends the run or the live session. Lets go of all held input and gives input back |
| `run_control_file` | `path` or `text` | Checks a control file, then starts it. Returns at once with the run id. A `path` that is not absolute is in `files.folder`. See [Control files](#control-files) |
| `status` | none | The state of the mod and the player. See [status](#status) |
| `list_worlds` | none | The local worlds of the instance, in the order `join_world` searches them |
| `screenshot` | `layers`, `max_width` | An image of the game. See [Screenshots](#screenshots) |

### status

`status` works at all times, and it does not start a session. To wait for a run to end, call `status` until `state` is `idle`.

```json
{
  "state": "running",
  "run": 7,
  "name": "spin",
  "step": 0,
  "ticks_in_step": 12,
  "repeat_passes": [],
  "ticks": 12,
  "last": { "run": 6, "name": null, "reason": "done", "why": null, "step": null, "ticks": 40 },
  "position": [12.5, 64.0, -30.2],
  "yaw": 90.0,
  "pitch": 0.0,
  "dimension": 0,
  "screen": "in_world",
  "features": { }
}
```

| Field | Value |
| --- | --- |
| `state` | `idle`, `running` (a control-file run) or `live` (a live session) |
| `run`, `name` | The id and `name` of the active run. `null` when idle |
| `step`, `ticks_in_step`, `repeat_passes` | Where the run is. `step` counts from 0 |
| `ticks` | Ticks since the run or session started |
| `last` | How the last run or session ended. `reason` is `done`, `failed`, `stopped` or `aborted`. `why` and `step` tell why it failed |
| `position`, `yaw`, `pitch`, `dimension` | The player. `dimension` is 0 (Overworld), 1 (Nether) or 2 (End) |
| `screen` | `in_world`, `title`, `loading`, or the game's name of the open screen, such as `inventory_screen` |
| `features` | The reads and game calls that this game build gives |

### Calling the tools from a program

The hub uses MCP over Streamable HTTP. A program that is not an MCP client, such as a Streamer.bot C# action, sends three HTTP requests. Each request is a `POST` to `http://127.0.0.1:28250/mcp` with these headers:

```
Authorization: Bearer <secret>
Content-Type: application/json
Accept: application/json, text/event-stream
```

1. **Open a session.** Send `initialize`. The reply has an `Mcp-Session-Id` header. Send that header on each later request.

   ```json
   {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"my-bot","version":"1.0"}}}
   ```

2. **Finish the handshake.** Send this notification. The reply is `202 Accepted` with no body.

   ```json
   {"jsonrpc":"2.0","method":"notifications/initialized"}
   ```

3. **Call a tool.** Send `tools/call` with the tool name and its arguments. Send as many calls as you need on the same session.

   ```json
   {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"headless_move","arguments":{"hold":["forward"],"for":"2s"}}}
   ```

The reply body is a Server-Sent Events stream. Find the line that starts with `data: {`. The JSON after `data: ` is the JSON-RPC reply. Read `result.isError` and `result.content[0].text`. The stream can also hold lines with an empty `data:`. Ignore them.

To close the session, send `DELETE` to the same URL with the `Mcp-Session-Id` header.

The hub accepts only requests to `127.0.0.1` or `localhost` from this computer. A request from a web page on another site is refused.

#### Example: curl

The bodies are in files, so that the shell does not change the quotes.

```powershell
Set-Content init.json '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"curl","version":"1.0"}}}'
Set-Content ready.json '{"jsonrpc":"2.0","method":"notifications/initialized"}'
Set-Content call.json '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"headless_press","arguments":{"key":"Q"}}}'

$url = "http://127.0.0.1:28250/mcp"
$auth = "Authorization: Bearer <secret>"
$type = "Content-Type: application/json"
$accept = "Accept: application/json, text/event-stream"

curl.exe -s -D headers.txt -H $auth -H $type -H $accept --data "@init.json" $url
$sid = (Select-String -Path headers.txt -Pattern '^mcp-session-id:\s*(\S+)').Matches[0].Groups[1].Value
curl.exe -s -H $auth -H $type -H $accept -H "Mcp-Session-Id: $sid" --data "@ready.json" $url
curl.exe -s -H $auth -H $type -H $accept -H "Mcp-Session-Id: $sid" --data "@call.json" $url
curl.exe -s -X DELETE -H $auth -H "Mcp-Session-Id: $sid" $url
```

#### Example: Streamer.bot

Make an action for the redeem with one **Execute C# Code** sub-action. On the **References** tab of the code window, add `System.Net.Http.dll`. Put the secret in a global variable named `ammlSecret`. Change `Tool` and `Arguments` for each redeem.

```csharp
using System;
using System.Linq;
using System.Net.Http;
using System.Text;

public class CPHInline
{
    const string Url = "http://127.0.0.1:28250/mcp";
    const string Tool = "headless_run_control_file";
    const string Arguments = "{\"text\":\"step \\\"turn\\\" {\\n  yaw = 360\\n  over = \\\"1s\\\"\\n}\\n\"}";

    public bool Execute()
    {
        string secret = CPH.GetGlobalVar<string>("ammlSecret", true);
        using (var http = new HttpClient())
        {
            http.DefaultRequestHeaders.Add("Authorization", "Bearer " + secret);
            http.DefaultRequestHeaders.Add("Accept", "application/json, text/event-stream");

            var init = Post(http, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":{\"name\":\"streamerbot\",\"version\":\"1.0\"}}}");
            if (!init.IsSuccessStatusCode) { CPH.LogWarn("AMML hub: " + (int)init.StatusCode); return false; }
            string session = init.Headers.GetValues("Mcp-Session-Id").First();
            http.DefaultRequestHeaders.Add("Mcp-Session-Id", session);

            Post(http, "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");
            var call = Post(http, "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"" + Tool + "\",\"arguments\":" + Arguments + "}}");
            string body = call.Content.ReadAsStringAsync().Result;
            string reply = body.Split('\n').Select(l => l.Trim()).LastOrDefault(l => l.StartsWith("data: {"));
            CPH.LogInfo("AMML hub reply: " + reply);

            http.DeleteAsync(Url).Wait();
            return reply != null && !reply.Contains("\"isError\":true");
        }
    }

    HttpResponseMessage Post(HttpClient http, string json)
    {
        return http.PostAsync(Url, new StringContent(json, Encoding.UTF8, "application/json")).Result;
    }
}
```

#### Redeems that end by themselves

A live session blocks the player's input until `release`, `stop` or `live.idle`. For a redeem, use one of these patterns, so that the player gets input back soon:

- **One control file (recommended).** Call `run_control_file` with `text`. The run ends by itself after the last step and gives input back. One call does the whole redeem.
- **Live calls, then `release`.** Call the action tools. Wait in the bot (for example, with a **Delay** sub-action) until the holds and turns are done. Then call `release`. If you call `release` too soon, it cuts the action short.

Some redeems as control-file text:

```hcl
# Drop the held item
step "press" { key = "Q" }
```

```hcl
# Spin around once
step "turn" {
  yaw  = 360
  over = "1s"
}
```

```hcl
# Turn around
step "turn" {
  yaw  = 180
  over = "10t"
}
```

```hcl
# Walk forward for 3 seconds
step "move" {
  hold = ["forward"]
  for  = "3s"
}
```

```hcl
# Jump 5 times
repeat {
  count = 5
  step "jump" { for = "1t" }
  step "wait" { for = "10t" }
}
```

```hcl
# Look up for 2 seconds, then look back down
step "turn" {
  pitch = -45
  over  = "5t"
}
step "wait" { for = "2s" }
step "turn" {
  pitch = 45
  over  = "5t"
}
```

A second redeem that comes during a run is refused with `a control file run is active`. To run redeems one after the other, put them in a blocking Streamer.bot action queue, and in each action, call `status` until `state` is `idle` before you call `run_control_file`.

### Local worlds

`join_world` matches a folder id first. The match must be exact. If no folder id matches, it matches a world name. The name match ignores case and spaces at the ends. The first match wins. The search order is the user folders, then `Shared`. An unknown world fails at once. It does not wait for a timeout.

The mod reads the worlds from the data folder that the game uses. That is `data_dir` in `<game>\amml\instance.hcl`. Without it, the mod uses `%APPDATA%`.

The mod reads the worlds from disk each time. Copy template worlds before you start the game. A world that you copy in later shows in `list_worlds`, but the game may refuse to open it, because the game built its world list at start.

`join_world` needs the game entries `LocalWorldStarter.startLocalWorld` and `WorldSystem.mLocalWorldStarter`. They come with an AMML release that has the new recipes. On a loader without them, the step is refused.

The game answers a world join at once with a result code. Code 3 means the game is not ready yet, and the mod asks again on a later frame. Any other code that is not a success fails the step with the reason.

### Screenshots

`screenshot` works on every screen, with or without a run.

| Argument | Default | Description |
| --- | --- | --- |
| `layers` | `"mods"` | `"mods"` includes mod overlays. `"game"` leaves them out |
| `max_width` | `1280` | A wider image is made smaller to this width. Allowed values are 64 to 3840 |

The reply holds the image and a text block. The files go to the `screenshots` folder in the mod data folder. The mod keeps the newest 20 files. The mod takes one screenshot at a time, and a second request is refused until the first ends. A screenshot that takes more than 5 seconds fails. The mod holds the `Overlay` claim (shared) only while a screenshot is in progress.

## Control files

A control file is HCL. A relative path is resolved against the `files.folder` of the game instance that runs the file.

```hcl
name = "example"

defaults {
  goal_timeout = "30s"
}

step "move" {
  hold = ["forward"]
  for  = "2s"
}

repeat {
  count = 3

  step "turn" {
    yaw  = 90
    over = "10t"
  }
}
```

The top level holds `name` (optional), one optional `defaults` block, `step` blocks and `repeat` blocks. Other blocks and unknown attributes are errors, and an error names its line.

### Durations

A duration is text. `"5s"` is 5 seconds (100 ticks). `"12t"` is 12 ticks. Seconds can have decimals. The game runs at 20 ticks a second. The shortest duration is 1 tick and the longest is one hour. The mod counts game ticks, not wall-clock time.

`defaults` holds one attribute, `goal_timeout`: the timeout of a goal step that does not set its own.

### Steps

A `step` has one label, its kind.

| Kind | Attributes | Does |
| --- | --- | --- |
| `move` | `hold` (a key or a list of keys), `for` | Holds keys. Keys: `forward`, `back`, `left`, `right`, `jump`, `sneak`, `sprint` |
| `jump` | `for` (default 1 tick) | Holds jump |
| `sneak` | `for` | Holds sneak |
| `sprint` | `for` | Holds sprint |
| `wait` | `for` | Does nothing |
| `turn` | `yaw`, `pitch`, `over` | Turns by this many degrees over the time. A missing `yaw` or `pitch` is 0 |
| `look_at` | `yaw`, `pitch`, `over` | Turns to this yaw and pitch over the time. All three are needed |
| `attack` | `hold` (optional) | Clicks attack, or holds it for `hold` |
| `use` | `hold` (optional) | Clicks use, or holds it for `hold` |
| `hotbar` | `slot` (1–9) | Chooses a hotbar slot |
| `press` | `key` (a key name: `E`, `Esc`, `F5`, `Enter`, `VK_0x01` to `VK_0xFF`) | Taps one key: down on one tick, up on the next. Names are the manager's key names, case ignored, and `Esc` means `Escape`. `Esc` with no screen open opens the pause menu. `W`, `A`, `S`, `D`, `Space`, `Shift`, `Ctrl` and `1`–`9` are refused; use their own steps |
| `scroll` | `steps` (not 0) | Turns the mouse wheel this many notches. The sign sets the direction |
| `command` | `text` (1 to 256 bytes, starts with `/`, no newline) | Sends one slash command to the server as the local player, once, and ends on the next tick. Commands such as `/tp` need cheats on, or operator permission on the server |
| `walk_to` | `x`, `z`, `y` (optional), `within` (default 0.5, at least 0.3), `sprint` (default false), `timeout` | Walks to a point and ends within `within` blocks of it |
| `walk_until_dimension` | `dimension` (`overworld`, `nether`, `end`), `timeout` | Walks forward until the player enters that dimension. Without `dimension`, until the dimension changes |
| `join_server` | `address`, `port` (default 19132), `timeout` | Joins a server. A run can start at the main menu |
| `join_world` | `world` (a folder id or a name), `timeout` | Opens a local world. A run can start at the main menu. It leaves the current world first |
| `leave_world` | `timeout` | Leaves the world for the main menu |

`walk_to`, `walk_until_dimension`, `join_server`, `join_world` and `leave_world` are goal steps. A goal step without `timeout` uses `goal_timeout`. If it passes its timeout, the run fails. The timeouts of `join_server`, `join_world` and `leave_world` count wall-clock time, because no world ticks at the main menu. A world can load slowly, so give `join_world` a long timeout, such as `"120s"`.

If no world matches the `world` text, the mod refuses the file with the line of the step.

`walk_until_dimension` never ends if the player is already in the named dimension, so it times out.

If the game build lacks a read that a goal step needs, the file is refused with the line of that step. Time steps still work.

### Repeat

```hcl
repeat {
  count   = 5
  timeout = "2m"

  step "wait" { for = "1s" }
}
```

`count` is 1 or more. `timeout` is a duration. A `repeat` needs `count`, `timeout` or both. With no `count` it repeats until the timeout or until the run stops. A `repeat` can hold steps and other `repeat` blocks.

### Limits

| Limit | Value |
| --- | --- |
| File size | 65536 bytes |
| Nested `repeat` depth | 4 |
| Steps, after repeats expand | 512 |
| Total run length | 72000 ticks (one hour) |

### Examples

[`examples/`](./examples) holds working files. Change the coordinates to fit your world.

- `square.hcl`: walk a square with time steps
- `square_tp.hcl`: the same square, started by a `/tp` command
- `walk_to.hcl`: two `walk_to` waypoints
- `mine_loop.hcl`: attack and turn, five times
- `portal.hcl`: walk into the Nether and back
- `join.hcl`: join a local server, walk, leave
- `join_world.hcl`: open a local world by name, walk, leave

## How a run ends

| Result | Cause |
| --- | --- |
| done | The last step finished |
| stopped | The `stop` tool, or you opened the mod manager panel |
| aborted | No game tick for the `run.watchdog` time |
| aborted | Another mod took the input claim |
| aborted | The mod was turned off |
| aborted | An internal error. The mod stays idle until you turn it off and on again |
| aborted | The run took more than twice its planned length in wall-clock time (at least 1 second). A goal timeout counts in full |
| aborted | The world was left, except during `join_server`, `join_world`, `leave_world` and a portal loading screen |
| failed | A goal step passed its timeout, or a join was refused |
| failed | The game refused a world join. The result names the reason: the world is not in the game's world list, another world start is in progress, the world was saved in a newer version of the game, the world has platform locked content that is not confirmed, the world was not found in the file system, or the world has slim cache data. Any other result code gives "the game refused it". Each result names the code |
| failed | The title screen came back after a join (`join_server` or `join_world`), so the join failed |
| failed | A screen opened over the world (pause menu, death screen, server form, chat). The result names the screen. A toast is not a screen |

During `join_server`, `join_world` and `leave_world`, the watchdog, the screen rule and the world-left rule are paused, and the step timeout counts wall-clock time. During a portal loading screen, the watchdog and the world-left rule are paused.

A run that the panel stopped does not start again when the panel closes.

## Building

Requires Windows x64, [mise](https://mise.jdx.dev), rustup and [cargo-nextest](https://nexte.st).

```powershell
mise trust
mise run preflight
mise run package
mise run test
```

## License

BSD 3-Clause. Copyright (c) 2026 Charles R. Portwood II. See [LICENSE](./LICENSE).
