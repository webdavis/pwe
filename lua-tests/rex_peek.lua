local actions
local opened
local closed
local open_answer
local open_failure
local shown
local viewed
local view_failure
local close_failure
local bindings

rex = {
  action = function(action)
    actions[action.name] = action
  end,
  bind = function(key, target)
    bindings[key] = target
  end,
  layout = {
    block = function(block)
      return { block = block }
    end,
  },
  session = {
    view = function(arguments)
      viewed = arguments.session_id
      if view_failure then
        return nil, view_failure
      end
      local layers = { { layer_id = "layer:tiled", kind = "tiled" } }
      for layer_id in pairs(shown) do
        layers[#layers + 1] = { layer_id = layer_id, kind = "floating" }
      end
      return { windows = { { window_id = "window:other", layers = {} }, { layers = layers } } }
    end,
    new_layer = function(arguments)
      opened[#opened + 1] = arguments
      if open_answer then
        shown[open_answer.layer_id] = true
      end
      return open_answer, open_failure
    end,
    close_layer = function(arguments)
      closed[#closed + 1] = arguments
      if close_failure then
        return nil, close_failure
      end
      shown[arguments.layer_id] = nil
      return {}, nil
    end,
  },
}

local function load_with(options)
  actions = {}
  opened = {}
  open_answer = { layer_id = "layer:peek", block_ids = { "block:peek" } }
  closed = {}
  shown = {}
  viewed = nil
  view_failure = nil
  bindings = {}
  open_failure = nil
  close_failure = nil
  assert(loadfile("rex/peek.lua"))(options, "/Users/me/.cargo/bin/pwe")
end

local function peek()
  return actions.pwe_peek.run({ session_id = "session:pressed", block_id = "block:pressed" })
end

local expect = dofile("lua-tests/support/expect.lua")

load_with({})
expect("the peek is an action named for pwe", actions.pwe_peek and actions.pwe_peek.title, "pwe: Peek")
peek()
local layer = opened[1]
expect("the peek opens one layer", #opened, 1)
expect("the layer opens in the pressed session", layer.session_id, "session:pressed")
expect(
  "the layer sits in the middle of the window",
  table.concat(layer.bounds, " "),
  table.concat({ 0.15, 0.2, 0.7, 0.6 }, " ")
)
expect("the layer takes focus", layer.focus, true)
local block = layer.layout.block
expect("the layer holds a terminal", block.flavor, "com.superlogical.terminal.shell")
expect("the terminal runs no login shell", block.options.shell, "none")
local command = block.options.command
expect("the terminal runs pwe", command[#command], "/Users/me/.cargo/bin/pwe")
expect(
  "pwe prints its detail at the terminal's width, then waits for a key",
  command[3],
  '"$0" statusbar --detail --width "$(tput cols)"; read -rsn1'
)

load_with({})
peek()
peek()
expect("the peek run while its layer is open opens nothing more", #opened, 1)
expect("the peek run while its layer is open closes that layer", closed[1] and closed[1].layer_id, "layer:peek")
expect("the layer closes in the pressed session", closed[1] and closed[1].session_id, "session:pressed")
peek()
expect("the peek run after it closed opens a layer again", #opened, 2)

load_with({})
peek()
shown = {}
peek()
expect("the peek whose layer closed by itself has nothing to close", #closed, 0)
expect("the peek whose layer closed by itself opens again", #opened, 2)
expect("the peek looks for its layer in the pressed session", viewed, "session:pressed")

load_with({})
peek()
view_failure = "session_not_found: no such session"
local looked, why = pcall(peek)
expect("a failure to read the session's view is raised", looked, false)
expect("the raised view failure is Rex's own words", why, "session_not_found: no such session")

load_with({})
open_answer, open_failure = nil, "conflict: the session has no windows"
local raised, failure = pcall(peek)
expect("a failure to open the peek is raised", raised, false)
expect("the raised failure is Rex's own words", failure, "conflict: the session has no windows")
open_answer, open_failure = { layer_id = "layer:peek", block_ids = { "block:peek" } }, nil
peek()
expect("after a failed open the peek opens rather than closes", #closed, 0)

load_with({})
peek()
close_failure = "not_found: no such layer"
raised, failure = pcall(peek)
expect("a failure to close the peek is raised", raised, false)
expect("the raised close failure is Rex's own words", failure, "not_found: no such layer")

load_with({ send_after = "ctrl+d" })
expect("the prefix then i runs the peek", bindings["ctrl+d>i"], "pwe_peek")
load_with({})
local prefixed = 0
for key in pairs(bindings) do
  if key:find(">", 1, true) then
    prefixed = prefixed + 1
  end
end
expect("without a prefix no prefixed key is bound", prefixed, 0)
expect("ctrl+shift+i runs the peek without a prefix", bindings["ctrl+shift+i"], "pwe_peek")
load_with({ send_after = "ctrl+d" })
expect("ctrl+shift+i runs the peek beside the prefixed key", bindings["ctrl+shift+i"], "pwe_peek")

print("rex peek: ok")
