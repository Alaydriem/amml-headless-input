# The steps of headless-input's in-game run, for amml's runner (docs/ingame.md in amml). The run drives the mod through
# its MCP hub: press, hotbar, control files (square, walk_to, turn and look_at, command, dimension), a screenshot,
# leave and join of the world, then the join of a Bedrock Dedicated Server. The logs are `loader`, `modmanager`,
# `headless-input` and `bds` (the server console).

# the loader line of the first real key down: the key-processor adapter (70.x) logs `first real key down`; the 26.6x
# adapter decides the key feed thread at that key and logs the bare `key feed thread is the game thread` (the 70.x line
# with `from: window` comes before any real key and does not count)
real_key='first real key down|key feed thread is the game thread[[:space:]]*$'
mcp_port=""
bds_port=""
token=""
status_json=""
last_reason=""
results=()
real_before=""
square_reason=""
walk_reason=""
look_reason=""
look_yaw=""
look_pitch=""
dimension_reason=""

# one MCP tool call; prints the result text (or `error: ...`)
mcp() { ps_run mcp-call.ps1 -Port "$mcp_port" -Token "$token" -Tool "$1" -ArgsJson "$2" | tr -d '\r'; }

read_status() { status_json=$(mcp status '{}'); }

# a field of the status reply: `status_field yaw`
status_field() { printf '%s' "$status_json" | grep -o -E "\"$1\":(\"[^\"]*\"|[^,}]*)" | head -n 1 | cut -d ':' -f 2- | tr -d '"'; }

# waits up to $1 s for the run state idle; then the reason of the last run is in last_reason
wait_idle() {
  local waited=0
  while [ "$waited" -lt "$1" ]; do
    read_status
    if [ "$(status_field state)" = "idle" ]; then
      last_reason=$(printf '%s' "$status_json" | grep -o -E '"reason":"[^"]*"' | head -n 1 | cut -d '"' -f 4)
      return 0
    fi
    alive || return 1
    sleep 1
    waited=$(( waited + 1 ))
  done
  echo "the run did not end within $1 s"
  return 1
}

run_file() {
  local text="$1" json
  json=$(printf '%s' "$text" | sed 's/\\/\\\\/g; s/"/\\"/g' | awk 'BEGIN { ORS = "\\n" } { print }')
  mcp run_control_file "{\"text\":\"$json\"}"
}

note() { results+=("$1"); echo "$1"; }

# a result row that passes when $2 is `yes`; $3 is the detail of a failure
check_value() {
  if [ "$2" = "yes" ]; then ok "$1"; else fail "$1" "$3"; fi
}

ingame_setup() {
  # the server functions need data_dir, which the runner has set by now
  . "$amml_root/scripts/ingame-bds.sh"
  # MCP on, on a port of its own, so the hub never meets another run
  mcp_port=$(ingame_port 0)
  bds_port=$(ingame_port 1)
  mkdir -p "$(mod_dir @alaydriem/headless-input)/config"
  printf 'mcp {\n  enabled = true\n  port    = %s\n}\n' "$mcp_port" > "$(mod_dir @alaydriem/headless-input)/config/config.hcl"
  echo "MCP port $mcp_port, server port $bds_port"
  # the multiplayer safety notices stop the scripted server join until a person accepts them
  run_option_set do_not_show_multiplayer_online_safety_warning 0 1
  run_option_set do_not_show_multiplayer_ip_safety_warning 0 1
  # the dedicated server the join answer row joins (downloaded once per instance)
  bds_ensure
  bds_configure "$bds_port"
  if ! bds_install_trust; then
    echo "no saved server trust: the server join of this run waits for a person to accept the game's trust prompt"
  fi
  log_add bds "$out_dir/bds.log"
}

ingame_cleanup() {
  bds_stop
}

ingame_play() {
  local try pos px pz tx tz reply shot_file
  wait_line modmanager "manager enabled" 180 || true
  wait_line headless-input "attached to the mod manager" 180 || true
  wait_line headless-input "the game tick reached the local player in this world" 180 || true
  # the hub binds the port after the settings reached the mod
  for try in 1 2 3 4 5 6 7 8 9 10; do
    token=$(ps_run mcp-call.ps1 -Port "$mcp_port" -Pair | tr -d '\r')
    case "$token" in error:* | "") token=""; sleep 3 ;; *) break ;; esac
  done
  if [ -n "$token" ]; then echo "paired with the hub on port $mcp_port"; else echo "pairing failed"; fi
  sleep 3
  [ -n "$token" ] && alive || return 0

  # HEADLESS_ONLY=join runs only the server join (the other rows then fail); for checking the join on its own
  if [ "${HEADLESS_ONLY:-}" != "join" ]; then
    echo "--- press before any real key"
    real_before=$(count_lines loader "$real_key")
    note "press: $(mcp press '{"key":"F1"}')"
    wait_line headless-input "key tap sent" 10 || true
    sleep 1
    mcp press '{"key":"F1"}' > /dev/null
    echo "real key downs before the press: $real_before"

    echo "--- hotbar"
    note "hotbar: $(mcp hotbar '{"slot":3}')"
    wait_line headless-input 'hotbar selected.*"slot":3|hotbar selected.*slot=3' 10 || true
    mcp release '{}' > /dev/null || true

    echo "--- square"
    note "square: $(run_file "$(cat "$steps_dir/../examples/square.hcl")")"
    wait_idle 60 || true
    square_reason="$last_reason"

    echo "--- walk_to"
    read_status
    pos=$(printf '%s' "$status_json" | grep -o -E '"position":\[[^]]*\]' | head -n 1 | sed 's/.*\[//; s/\]//')
    px=$(printf '%s' "$pos" | cut -d ',' -f 1)
    pz=$(printf '%s' "$pos" | cut -d ',' -f 3)
    tx=$(awk -v x="$px" 'BEGIN { printf "%.1f", x + 3 }')
    tz="$pz"
    note "walk_to from $px,$pz to $tx: $(run_file "$(printf 'name = "walk-to"\n\nstep "walk_to" {\n  x      = %s\n  z      = %s\n  within = 1.0\n}\n' "$tx" "$tz")")"
    wait_idle 40 || true
    walk_reason="$last_reason"

    echo "--- turn and look_at"
    note "look: $(run_file "$(printf 'name = "look"\n\nstep "turn" {\n  yaw  = 90\n  over = "10t"\n}\n\nstep "look_at" {\n  yaw   = 0\n  pitch = 30\n  over  = "10t"\n}\n')")"
    wait_idle 30 || true
    look_reason="$last_reason"
    read_status
    look_yaw=$(status_field yaw)
    look_pitch=$(status_field pitch)
    echo "look read yaw=$look_yaw pitch=$look_pitch"

    echo "--- command"
    note "command: $(run_file "$(printf 'name = "say"\n\nstep "command" {\n  text = "/say headless"\n}\n\nstep "wait" {\n  for = "1s"\n}\n')")"
    wait_idle 20 || true
    wait_line headless-input "a command was sent to the server" 5 || true

    echo "--- screenshot"
    reply=$(mcp screenshot '{"layers":"game","max_width":640}')
    echo "screenshot: ${reply:0:160}"
    wait_line headless-input "screenshot written" 15 || true
    shot_file=$(ls -t "$(mod_dir @alaydriem/headless-input)/data/screenshots/"*.png 2> /dev/null | head -n 1 || true)
    [ -z "$shot_file" ] || cp "$shot_file" "$out_dir/screenshot.png"

    echo "--- dimension"
    note "dimension: $(run_file "$(printf 'name = "nether"\n\nstep "command" {\n  text = "/execute in nether run tp @s 0 100 0"\n}\n\nstep "walk_until_dimension" {\n  dimension = "nether"\n  timeout   = "40s"\n}\n')")"
    wait_idle 60 || true
    dimension_reason="$last_reason"

    echo "--- leave"
    note "leave: $(mcp leave_world '{"timeout":"60s"}')"
    wait_line headless-input "asking the game to leave the world" 30 || true
    wait_idle 90 || true
    sleep 5

    echo "--- join world"
    note "join_world: $(mcp join_world "{\"world\":\"$world\",\"timeout\":\"120s\"}")"
    wait_line headless-input "the game took the world join" 60 || true
    wait_idle 150 || true
    wait_line headless-input "the game tick reached the local player in this world" 120 1 || true
    sleep 5
  fi

  echo "--- servers tab and join answer"
  bds_start "$out_dir/bds.log" || true
  note "join_server: $(mcp join_server "{\"address\":\"127.0.0.1\",\"port\":$bds_port,\"timeout\":\"240s\"}")"
  wait_line headless-input "screen after the servers tab was asked" 120 || true
  # what the game shows once the join started (the first join of an instance asks a person to trust the server key)
  wait_line headless-input "the game took the join" 30 || true
  sleep 3
  shot join-screen
  if [ -f "$bds_trust_dir/storage_object" ]; then
    wait_line headless-input "the game answered the join" 90 || true
  else
    # the input lease blocks the person's click: end the live session (the game's join goes on) and wait for the click
    mcp release '{}' > /dev/null || true
    echo "accept 'Trust and Join' in the game window now (waiting up to 240 s)"
    wait_line headless-input "the game answered the join" 240 || true
  fi
  # the join answer comes at login; the player is in the server's world only at its spawn line
  wait_line bds "Player Spawned" 60 || true
  sleep 3
  shot server-world
  # the game writes its trust of the server key into storage_object once a person accepted; keep it for later runs
  bds_save_trust
  bds_stop
  wait_idle 120 || true

  echo "--- first real key"
  post_key 135
  wait_line loader "$real_key" 10 || true
}

ingame_check() {
  local first_key shot_bytes look_ok line
  check headless-input "attached to the mod manager" "link: attached to the mod manager"
  check headless-input "the game tick reached the local player in this world" "tick: the game tick reached the local player" 2
  check loader 'event offered .*"client\.game_tick"' "loader: client.game_tick offered"
  check headless-input "key tap sent" "press: key tap sent"
  first_key=$(run_lines loader | grep -n -m 1 -E "$real_key" | cut -d ':' -f 1 || true)
  if [ "${real_before:-1}" = "0" ]; then
    ok "press came before any real key down (first real key down line at loader line ${first_key:-none})"
  else
    fail "press before any real key" "${real_before:-unknown} real key downs before"
  fi
  check headless-input 'hotbar selected' "hotbar: hotbar selected slot=3"
  check_value "square: the run ended done" "$([ "$square_reason" = "done" ] && echo yes)" "last reason ${square_reason:-none}"
  check_value "position: walk_to ended done" "$([ "$walk_reason" = "done" ] && echo yes)" "last reason ${walk_reason:-none}"
  look_ok=$(awk -v y="${look_yaw:-999}" -v p="${look_pitch:-999}" 'BEGIN { d = y; if (d < 0) d = -d; e = p - 30; if (e < 0) e = -e; print (d <= 1 && e <= 1) ? "yes" : "no" }')
  check_value "rotation: look read yaw=0 pitch=30 within 1 degree" "$([ "$look_reason" = "done" ] && [ "$look_ok" = "yes" ] && echo yes)" "reason ${look_reason:-none}, yaw=${look_yaw:-none} pitch=${look_pitch:-none}"
  check headless-input "a command was sent to the server" "command: a command was sent to the server"
  check headless-input "screenshot written" "screenshot: screenshot written"
  shot_bytes=$(size_of "$out_dir/screenshot.png")
  check_value "screenshot: the PNG exists" "$([ "$shot_bytes" -gt 2000 ] && echo yes)" "$shot_bytes bytes"
  check_value "dimension: walk_until_dimension nether ended done" "$([ "$dimension_reason" = "done" ] && echo yes)" "last reason ${dimension_reason:-none}"
  check headless-input "asking the game to leave the world" "leave: asking the game to leave the world"
  check loader "leave world asked" "leave: the loader asked the game to leave"
  check headless-input "the game took the world join" "join world: the game took the world join"
  check headless-input "screen after the servers tab was asked" "servers tab: screen after the servers tab was asked"
  check headless-input "the game answered the join" "join result: the game answered the join"
  check loader "actor position measured" "position: actor position measured"
  check_value "join result: the player spawned in the server world" "$(grep -q 'Player Spawned' "$out_dir/bds.log" 2> /dev/null && echo yes)" "$(grep -m 1 -i 'player\|error' "$out_dir/bds.log" 2> /dev/null || echo 'no player line')"
  check loader "$real_key" "key feed: first real key down"
  info "position measured" "$(run_lines loader | grep -m 1 -o -E 'actor position measured.*' || echo none)"
  info "key feed" "$(run_lines loader | grep -o -E 'key feed thread is the game thread.*|first real key down.*' | tr '\n' ' ')"
  info "join answer" "$(run_lines headless-input | grep -m 1 -o -E 'the game answered the join.*' || echo none)"
  info "screen names" "$(run_lines loader | grep -o -E 'top screen name .*' | tr '\n' ' ')"
  for line in "${results[@]}"; do info "tool" "$line"; done
  [ ! -f "$out_dir/screenshot.png" ] || info "screenshot" "$out_dir/screenshot.png"
  return 0
}
