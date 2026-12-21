local actions
local bound
local queued
local sent
local foreground
local kind
local process_failure
local run_failure
local kind_failure
local timed_out
local silent_exit_code

rex = {
  action = function(action)
    actions[action.name] = action
  end,
  bind = function(key, target)
    bound[key] = target
  end,
  block = {
    call = function(creator, method, arguments)
      if method == "process" then
        if process_failure then
          error(process_failure, 0)
        end
        return { foreground = foreground and { name = foreground } or nil }
      end
      sent[#sent + 1] = { creator = creator, method = method, arguments = arguments }
      return {}
    end,
  },
  client = {
    queue = function(name, arguments)
      queued[#queued + 1] = { name = name, arguments = arguments }
    end,
  },
  exec = function(argv, options)
    local asked = table.concat(argv, " ")
    if asked ~= "/Users/me/.cargo/bin/pwe clipboard get kind" or options.timeout ~= 2 then
      return nil, "not run: " .. asked
    end
    if run_failure then
      return nil, run_failure
    end
    if kind_failure then
      return { ok = false, code = 1, stdout = "", stderr = kind_failure }
    end
    if timed_out then
      return { ok = false, code = -1, signal = "SIGTERM", timed_out = true, stdout = "", stderr = "" }
    end
    if silent_exit_code then
      return { ok = false, code = silent_exit_code, stdout = "", stderr = "" }
    end
    return { ok = true, code = 0, stdout = kind .. "\n", stderr = "" }
  end,
}

local function load_paste(options)
  actions = {}
  bound = {}
  queued = {}
  sent = {}
  foreground = nil
  kind = nil
  process_failure = nil
  run_failure = nil
  kind_failure = nil
  timed_out = nil
  silent_exit_code = nil
  assert(loadfile("rex/paste.lua"))(options or {}, "/Users/me/.cargo/bin/pwe")
end

local function paste()
  return actions.pwe_paste.run({ session_id = "session:pressed", block_id = "block:pressed" })
end

local expect = dofile("lua-tests/support/expect.lua")

load_paste()
foreground = "zsh"

paste()

expect("the paste outside omp asks Rex for its own paste", queued[1] and queued[1].name, "pane.paste")
expect("the paste outside omp asks Rex for nothing more", #queued + #sent, 1)

load_paste()
foreground = "omp"
kind = "text"

paste()

local key = sent[1] and sent[1].arguments.parts[1].key
expect("the paste in omp of text presses ctrl+shift+v", key, "ctrl+shift+v")
expect("the key goes to the terminal the paste was pressed in", sent[1].arguments.block_id, "block:pressed")
expect("the key goes to a terminal", sent[1].creator .. " " .. sent[1].method, "com.superlogical.terminal input")
expect("the paste in omp asks Rex for nothing more", #queued + #sent, 1)

load_paste()
foreground = "omp"
process_failure = "block_not_found: no such block"

local learned, unknown = pcall(paste)

expect(
  "the paste that cannot learn what runs in the pane asks Rex for its own paste",
  queued[1] and queued[1].name,
  "pane.paste"
)
expect("the paste that cannot learn what runs in the pane asks Rex for nothing more", #queued + #sent, 1)
expect("the paste that cannot learn what runs in the pane raises", learned, false)
expect("the raised failure is what Rex said", unknown, "block_not_found: no such block")

load_paste()
foreground = "omp"
kind = "image"

paste()

expect("the paste in omp of an image presses ctrl+v", sent[1] and sent[1].arguments.parts[1].key, "ctrl+v")
expect("the image's key goes to the terminal the paste was pressed in", sent[1].arguments.block_id, "block:pressed")
expect("the paste in omp of an image asks Rex for nothing more", #queued + #sent, 1)

load_paste()
foreground = "omp"
run_failure = "/Users/me/.cargo/bin/pwe: No such file or directory"

local pasted, failure = pcall(paste)

expect(
  "the paste in omp that cannot run pwe still presses ctrl+shift+v",
  sent[1] and sent[1].arguments.parts[1].key,
  "ctrl+shift+v"
)
expect("the paste in omp that cannot run pwe raises", pasted, false)
expect("the raised failure is Rex's own words", failure, "/Users/me/.cargo/bin/pwe: No such file or directory")

load_paste()
foreground = "omp"
kind_failure = "pwe: clipboard: the pasteboard cannot be read\n"

local pasted_anyway, why = pcall(paste)

expect(
  "the paste in omp whose pwe failed still presses ctrl+shift+v",
  sent[1] and sent[1].arguments.parts[1].key,
  "ctrl+shift+v"
)
expect("the paste in omp whose pwe failed raises", pasted_anyway, false)
expect("the raised failure is what pwe printed", why, "pwe: clipboard: the pasteboard cannot be read\n")

load_paste()
foreground = nil

paste()

expect(
  "the paste in a pane with no foreground program asks Rex for its own paste",
  queued[1] and queued[1].name,
  "pane.paste"
)
expect("the paste in a pane with no foreground program asks Rex for nothing more", #queued + #sent, 1)

load_paste()
foreground = "omp"
timed_out = true

local pasted_in_time, late = pcall(paste)

expect(
  "the paste in omp whose pwe did not answer in time still presses ctrl+shift+v",
  sent[1] and sent[1].arguments.parts[1].key,
  "ctrl+shift+v"
)
expect("the paste in omp whose pwe did not answer in time raises", pasted_in_time, false)
expect(
  "the raised failure says pwe did not answer in time",
  late,
  "pwe clipboard get kind did not answer within 2 seconds"
)

load_paste()
foreground = "omp"
silent_exit_code = 3

local pasted_before_silence, silence = pcall(paste)

expect(
  "the paste in omp whose pwe failed silently still presses ctrl+shift+v",
  sent[1] and sent[1].arguments.parts[1].key,
  "ctrl+shift+v"
)
expect("the paste in omp whose pwe failed silently raises", pasted_before_silence, false)
expect(
  "the raised failure says how pwe exited",
  silence,
  "pwe clipboard get kind exited with code 3 and printed no reason"
)

load_paste()

local keys_bound = next(bound)

expect("the paste binds no key unless the config names one", keys_bound, nil)

load_paste({ paste_keys = { "cmd+v", "ctrl+d>v" } })

local keys_running_the_paste = { bound["cmd+v"], bound["ctrl+d>v"] }

expect(
  "the paste runs on each key the config names for it",
  table.concat(keys_running_the_paste, " "),
  "pwe_paste pwe_paste"
)

print("rex paste: ok")
