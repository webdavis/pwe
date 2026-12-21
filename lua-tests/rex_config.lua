local function source(name)
  local file = assert(io.open("rex/" .. name .. ".lua"))
  local text = file:read("*a")
  file:close()
  return text
end

local sources = string.format(
  "local sources = { watch = %q, record = %q, front = %q, navigate = %q, last_pane = %q, watcher = %q, peek = %q, paste = %q }\n",
  source("watch"),
  source("record"),
  source("front"),
  source("navigate"),
  source("last_pane"),
  source("watcher"),
  source("peek"),
  source("paste")
)
local config = assert(loadstring(sources .. 'local pwe = "/somewhere/pwe"\n' .. source("config"), "=config"))

local bindings

rex = {
  bind = function(key, target)
    bindings[key] = target
  end,
  action = function() end,
}

local function keys_with(options)
  bindings = {}
  config(options)
  local keys = {}
  for key in pairs(bindings) do
    keys[#keys + 1] = key
  end
  table.sort(keys)
  return table.concat(keys, " ")
end

local expect = dofile("lua-tests/support/expect.lua")

expect(
  "the config binds the four moves, the last pane, the key Neovim sends back, and the peek",
  keys_with({}),
  "ctrl+\\ ctrl+alt+shift+super+f20 ctrl+h ctrl+j ctrl+k ctrl+l ctrl+shift+i"
)
expect(
  "the keys the user chose reach both features",
  keys_with({ keys = { left = "alt+h", last = "alt+tab" } }),
  "alt+h alt+tab ctrl+alt+shift+super+f20 ctrl+j ctrl+k ctrl+l ctrl+shift+i"
)

local opened
local actions = {}
rex.action = function(action)
  actions[action.name] = action
end
rex.layout = {
  block = function(block)
    return block
  end,
}
rex.session = {
  view = function()
    return { windows = {} }
  end,
  new_layer = function(arguments)
    opened = arguments
    return { layer_id = "layer:peek", block_ids = { "block:peek" } }
  end,
}
config({})
actions.pwe_peek.run({ session_id = "session:pressed" })
local command = opened and opened.layout.options.command
expect(
  "a config run with options alone, as an older loader runs it, runs the pwe it names",
  command and command[#command],
  "/somewhere/pwe"
)

actions = {}

config({})

expect("the config defines the paste", actions.pwe_paste and actions.pwe_paste.title, "pwe: Paste")

print("rex config: ok")
