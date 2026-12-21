local options, pwe = ...
local detail = '"$0" statusbar --detail --width "$(tput cols)"; read -rsn1'
local open

local function peek(context)
  if open then
    local layer = open.layer_id
    open = nil
    local closed, failure = rex.session.close_layer({ session_id = context.session_id, layer_id = layer })
    if closed == nil then
      error(failure, 0)
    end
    return
  end
  local failure
  open, failure = rex.session.new_layer({
    session_id = context.session_id,
    bounds = { 0.15, 0.2, 0.7, 0.6 },
    focus = true,
    layout = rex.layout.block({
      flavor = "com.superlogical.terminal.shell",
      options = { command = { "/bin/bash", "-c", detail, pwe }, shell = "none" },
    }),
  })
  if open == nil then
    error(failure, 0)
  end
end

rex.on("block_closed", function(_, event)
  if open and event.block_id == open.block_ids[1] then
    open = nil
  end
end)

rex.action({ name = "pwe_peek", title = "pwe: Peek", run = peek })
rex.bind("ctrl+shift+i", "pwe_peek")

if options.send_after then
  rex.bind(options.send_after .. ">i", "pwe_peek")
end
