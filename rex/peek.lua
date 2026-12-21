local _, pwe = ...
local detail = '"$0" statusbar --detail --width "$(tput cols)"; read -rsn1'

local function peek(context)
  rex.session.new_layer({
    session_id = context.session_id,
    bounds = { 0.15, 0.2, 0.7, 0.6 },
    focus = true,
    layout = rex.layout.block({
      flavor = "com.superlogical.terminal.shell",
      options = { command = { "/bin/bash", "-c", detail, pwe }, shell = "none" },
    }),
  })
end

rex.action({ name = "pwe_peek", title = "pwe: Peek", run = peek })
